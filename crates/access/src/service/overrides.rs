// ------------------------------------------------------------------------------
//
//     _  __    _    __  __ ____  _   _ ____
//    | |/ /   / \  |  \/  |  _ \| | | / ___|
//    | ' /   / _ \ | |\/| | |_) | | | \___ \
//    | . \  / ___ \| |  | |  __/| |_| |___) |
//    |_|\_\/_/   \_\_|  |_|_|    \___/|____/
//
//    Knowledge Academic Modular Platform for Universal Study
//
// ------------------------------------------------------------------------------
//
// This file is part of Kampus - https://github.com/didactika/kampus
//
// Kampus is free software: you can redistribute it and/or modify it under the terms of the
// GNU Affero General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// Kampus is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without
// even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License along with Kampus.
// If not, see <https://www.gnu.org/licenses/>.
//
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Overrides: how a role's value for a permission changes in a scope and its descendants.

use kampus_common::{Error, ErrorKind, FieldError, Result};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::events::OVERRIDE_CHANGED;
use crate::permissions::{OVERRIDE_RISKY, OVERRIDE_UPDATE};
use crate::service::history::Told;
use crate::service::role::principal;
use crate::{Access, Actor, AllowanceKind, RoleId, ScopeId, ScopeKind, Value, sql};

impl Access {
    /// Sets the value of a role for a permission in a scope and its descendants, whatever override there was.
    ///
    /// # Errors
    ///
    /// As [`Access::change_override`].
    pub async fn set_override(
        &self,
        actor: &Actor,
        scope: ScopeId,
        role: RoleId,
        permission: &str,
        value: Option<Value>,
    ) -> Result<()> {
        self.change_override(actor, scope, role, permission, None, value)
            .await
            .map(drop)
    }

    /// Sets the value of a role for a permission in a scope and its descendants, in place of the override of
    /// `version` (0 when there was none); `None` inherits again, which deletes the override. Answers the version of
    /// the override that is left, 0 when there is none: a version never comes back.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permissions or the allowance, `precondition_failed`
    /// (`access.override_changed`) when the override is no longer the one of `version`, `validation` below the
    /// permission's lowest kind, `conflict` when it would leave the campus without anyone to manage it.
    pub async fn change_override(
        &self,
        actor: &Actor,
        scope: ScopeId,
        role: RoleId,
        permission: &str,
        version: Option<i32>,
        value: Option<Value>,
    ) -> Result<i32> {
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(sql(format!("select lowest_kind, cardinality(risks) > 0 as risky from {} where code = $1 and retired_at is null", self.table("permission"))))
            .bind(permission)
            .fetch_optional(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .ok_or_else(|| Error::not_found("access.permission_not_found").with_param("permission", permission))?;
        let lowest: ScopeKind = row.get::<String, _>("lowest_kind").parse()?;
        let path = self.path(&mut tx, scope).await?;
        if path[0].kind.rank() > lowest.rank() {
            return Err(Error::validation(
                "access.override_below_lowest_kind",
                vec![FieldError::new("scope", "kind")],
            )
            .with_param("lowest_kind", lowest.as_str()));
        }
        self.require_with_allowance(
            &mut tx,
            actor,
            OVERRIDE_UPDATE,
            scope,
            role,
            AllowanceKind::Override,
        )
        .await?;
        if row.get::<bool, _>("risky")
            && !self
                .evaluate(&mut tx, actor, OVERRIDE_RISKY, scope, false)
                .await?
                .allowed
        {
            return Err(Error::permission_denied("access.denied").with_param("permission", OVERRIDE_RISKY));
        }
        let managed = self.managed_from(&mut tx, &[scope]).await?;
        let (stored, before) = self.override_there_in(&mut tx, scope, role, permission).await?;
        if version.is_some_and(|version| version != stored) {
            return Err(
                Error::new(ErrorKind::PreconditionFailed, "access.override_changed")
                    .with_param("version", stored.to_string()),
            );
        }
        if before == value {
            return Ok(stored);
        }
        let key = format!("{scope}/{role}/{permission}");
        let left = self
            .write_override_in(&mut tx, scope, role, permission, value)
            .await?;
        self.ensure_still_managed(&mut tx, &managed).await?;
        self.record(
            &mut tx,
            principal(actor),
            "permission_override",
            &key,
            before.map(|v| json!(v)),
            value.map(|v| json!(v)),
        )
        .await?;
        let told = Told {
            code: OVERRIDE_CHANGED,
            scope,
            actor: principal(actor),
            object: role.as_uuid(),
            payload: json!({
                "scope": scope, "role": role, "permission": permission, "before": before, "value": value,
            }),
        };
        self.tell(&mut tx, told).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(left)
    }

    /// The version and the value of an override, 0 and none when there is none. The overrides of a scope are written
    /// one at a time, so nobody else changes it until the transaction ends.
    async fn override_there_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        role: RoleId,
        permission: &str,
    ) -> Result<(i32, Option<Value>)> {
        sqlx::query(sql(format!(
            "select 1 from {} where id = $1 for no key update",
            self.table("scope")
        )))
        .bind(scope.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let there = sqlx::query(sql(format!(
            "select value, version from {} where scope_id = $1 and role_id = $2 and permission_code = $3",
            self.table("permission_override")
        )))
        .bind(scope.as_uuid())
        .bind(role.as_uuid())
        .bind(permission)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        match there {
            Some(row) => Ok((row.get("version"), Some(row.get::<String, _>("value").parse()?))),
            None => Ok((0, None)),
        }
    }

    /// Writes an override, or takes it away, and answers the version left: a new one goes on from the changes there
    /// were, so that it never has a version someone read of an earlier one.
    async fn write_override_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        role: RoleId,
        permission: &str,
        value: Option<Value>,
    ) -> Result<i32> {
        let table = self.table("permission_override");
        let statement = match value {
            Some(_) => format!(
                "insert into {table} (scope_id, role_id, permission_code, value, version)
                 values ($1, $2, $3, $4, 1 + (select count(*)::int from {} where entity = 'permission_override'
                     and entity_key = $1::text || '/' || $2::text || '/' || $3))
                 on conflict (scope_id, role_id, permission_code) do update
                     set value = excluded.value, version = {table}.version + 1
                 returning version",
                self.table("change")
            ),
            None => format!(
                "delete from {table} where scope_id = $1 and role_id = $2 and permission_code = $3
                     and $4::text is null returning 0"
            ),
        };
        sqlx::query_scalar(sql(statement))
            .bind(scope.as_uuid())
            .bind(role.as_uuid())
            .bind(permission)
            .bind(value.map(Value::as_str))
            .fetch_one(conn)
            .await
            .map_err(kampus_db::classify)
    }

    /// Gives a scope that was just made the overrides of another of the same campus, as the copy of an activity needs,
    /// and records each. What takes a permission away always goes with the copy, so it opens nothing; what gives one
    /// goes only when the person who copies could give it there.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn copy_overrides_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        source: ScopeId,
        target: ScopeId,
    ) -> Result<()> {
        let rows = sqlx::query(sql(format!(
            "select o.role_id, o.permission_code, o.value, cardinality(p.risks) > 0 as risky from {} o
             join {} p on p.code = o.permission_code and p.retired_at is null
             where o.scope_id = $1 order by o.role_id, o.permission_code",
            self.table("permission_override"),
            self.table("permission")
        )))
        .bind(source.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if rows.is_empty() {
            return Ok(());
        }
        let gives = self
            .evaluate(&mut *conn, actor, OVERRIDE_UPDATE, target, false)
            .await?
            .allowed;
        let gives_risky = gives
            && self
                .evaluate(&mut *conn, actor, OVERRIDE_RISKY, target, false)
                .await?
                .allowed;
        for row in &rows {
            let role = RoleId::from_uuid(row.get("role_id"));
            let permission: String = row.get("permission_code");
            let value: Value = row.get::<String, _>("value").parse()?;
            let may = if row.get("risky") { gives_risky } else { gives };
            if value == Value::Allow && !may {
                continue;
            }
            self.write_override_in(&mut *conn, target, role, &permission, Some(value))
                .await?;
            let key = format!("{target}/{role}/{permission}");
            self.record(
                &mut *conn,
                principal(actor),
                "permission_override",
                &key,
                None,
                Some(json!(value)),
            )
            .await?;
            let told = Told {
                code: OVERRIDE_CHANGED,
                scope: target,
                actor: principal(actor),
                object: role.as_uuid(),
                payload: json!({
                    "scope": target, "role": role, "permission": permission, "before": null, "value": value,
                }),
            };
            self.tell(&mut *conn, told).await?;
        }
        Ok(())
    }
}
