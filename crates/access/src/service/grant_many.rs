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

//! Grants a module gives to many people at once, or takes back, in a fixed number of queries: what changing a method
//! that enrolled thousands costs. Each one is recorded and told as if it were made alone.

use std::collections::BTreeMap;

use kampus_common::{Error, Result, Timestamp};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::events::{GRANT_CREATED, GRANT_REMOVED};
use crate::{Access, GrantId, PrincipalId, RoleId, ScopeId, sql};

/// The grant of a role to a person: from when it holds, and until when if it ends.
pub type Period = (PrincipalId, Timestamp, Option<Timestamp>);

impl Access {
    /// Grants a role in a scope to people on behalf of a module, each for a period of their own, inside the caller's
    /// transaction; returns the grants in the order of the people.
    ///
    /// # Errors
    ///
    /// As [`Access::grant_for_module`]; one that is refused grants none.
    pub async fn grant_many_for_module_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        role: RoleId,
        scope: ScopeId,
        people: &[Period],
    ) -> Result<Vec<GrantId>> {
        if people.is_empty() {
            return Ok(Vec::new());
        }
        self.require_assignable_in(&mut *conn, role, scope).await?;
        let grants: Vec<GrantId> = people.iter().map(|_| GrantId::generate()).collect();
        let ids: Vec<uuid::Uuid> = grants.iter().map(GrantId::as_uuid).collect();
        let principals: Vec<uuid::Uuid> = people.iter().map(|(p, _, _)| p.as_uuid()).collect();
        let from: Vec<_> = people.iter().map(|(_, f, _)| f.as_offset_date_time()).collect();
        let until: Vec<_> = people
            .iter()
            .map(|(_, _, u)| u.map(|u| u.as_offset_date_time()))
            .collect();
        sqlx::query(sql(format!(
            "insert into {} (id, role_id, scope_id, principal_id, origin, origin_module, valid_from, valid_until)
             select g.id, $2, $3, g.principal, 'module', $4, g.valid_from, g.valid_until
             from unnest($1::uuid[], $5::uuid[], $6::timestamptz[], $7::timestamptz[])
                 as g(id, principal, valid_from, valid_until)",
            self.table("grant")
        )))
        .bind(&ids)
        .bind(role.as_uuid())
        .bind(scope.as_uuid())
        .bind(module)
        .bind(&principals)
        .bind(&from)
        .bind(&until)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let after = people
            .iter()
            .map(|(to, _, _)| {
                json!({ "role": role, "scope": scope, "principal": to, "origin": "module", "module": module })
            })
            .collect();
        self.record_grants_in(&mut *conn, &ids, "after", after).await?;
        let told = people.iter().zip(&grants).map(|((to, from, until), grant)| {
            (
                grant.as_uuid(),
                json!({
                    "grant": grant, "role": role, "scope": scope, "principal": to, "module": module,
                    "valid_from": from, "valid_until": until,
                }),
            )
        });
        self.tell_many(conn, GRANT_CREATED, scope, told.collect()).await?;
        Ok(grants)
    }

    /// Removes grants a module owns inside the caller's transaction. They are of scopes below a campus, as those of
    /// courses are, so no campus is left without anyone to manage it.
    ///
    /// # Errors
    ///
    /// `conflict` (`access.grant_not_owned`) when one of them is not of the module or is held in a campus or above it.
    pub async fn revoke_many_for_module_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        grants: &[GrantId],
    ) -> Result<()> {
        if grants.is_empty() {
            return Ok(());
        }
        let ids: Vec<uuid::Uuid> = grants.iter().map(GrantId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "delete from {} g using {} s where g.id = any($1) and g.origin_module = $2 and s.id = g.scope_id
                 and s.kind not in ('platform', 'tenant', 'campus')
             returning g.id, g.role_id, g.scope_id, g.principal_id",
            self.table("grant"),
            self.table("scope")
        )))
        .bind(&ids)
        .bind(module)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if rows.len() != grants.len() {
            return Err(Error::conflict("access.grant_not_owned").with_param("module", module.to_owned()));
        }
        let removed: Vec<uuid::Uuid> = rows.iter().map(|r| r.get("id")).collect();
        let before = rows
            .iter()
            .map(|r| {
                json!({
                    "role": RoleId::from_uuid(r.get("role_id")),
                    "scope": ScopeId::from_uuid(r.get("scope_id")),
                    "principal": PrincipalId::from_uuid(r.get("principal_id")),
                })
            })
            .collect();
        self.record_grants_in(&mut *conn, &removed, "before", before)
            .await?;
        let mut told: BTreeMap<ScopeId, Vec<(uuid::Uuid, serde_json::Value)>> = BTreeMap::new();
        for r in &rows {
            let scope = ScopeId::from_uuid(r.get("scope_id"));
            let grant: uuid::Uuid = r.get("id");
            told.entry(scope).or_default().push((
                grant,
                json!({
                    "grant": GrantId::from_uuid(grant), "role": RoleId::from_uuid(r.get("role_id")), "scope": scope,
                    "principal": PrincipalId::from_uuid(r.get("principal_id")), "module": module,
                }),
            ));
        }
        for (scope, changes) in told {
            self.tell_many(&mut *conn, GRANT_REMOVED, scope, changes).await?;
        }
        Ok(())
    }

    /// Records grants made, by what is `after` them, or removed, by what was `before`.
    async fn record_grants_in(
        &self,
        conn: &mut PgConnection,
        grants: &[uuid::Uuid],
        side: &str,
        values: Vec<serde_json::Value>,
    ) -> Result<()> {
        let ids: Vec<uuid::Uuid> = grants.iter().map(|_| uuid::Uuid::now_v7()).collect();
        sqlx::query(sql(format!(
            "insert into {} (id, entity, entity_key, {side}, at)
             select c.id, 'grant', c.grant_id::text, c.value, $4
             from unnest($1::uuid[], $2::uuid[], $3::jsonb[]) as c(id, grant_id, value)",
            self.table("change")
        )))
        .bind(&ids)
        .bind(grants)
        .bind(&values)
        .bind(self.now().as_offset_date_time())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }
}
