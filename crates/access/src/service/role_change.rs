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

//! Changes of a role: its name, where it may be granted, whom it may act on, the value it gives each permission, its
//! second factor, its template, and its end. Each needs `access.role.manage` in the campus of the role, moves its
//! version on, and is recorded and told. Whoever changes a role they read names the version they read.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::{Error, ErrorKind, FieldError, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::postgres::PgDatabaseError;
use sqlx::{PgConnection, Row};

use crate::events::ROLE_DELETED;
use crate::permissions::ROLE_MANAGE;
use crate::service::history::Told;
use crate::service::role::principal;
use crate::{Access, Actor, AllowanceKind, RoleDifference, RoleId, ScopeId, ScopeKind, Value, sql};

/// The longest name of a role, in characters.
const LONGEST_NAME: usize = 100;

/// The roles a role may act on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct Allowances {
    /// Those it may grant.
    pub grant: BTreeSet<RoleId>,
    /// Those whose permissions it may override.
    pub r#override: BTreeSet<RoleId>,
    /// Those it may see a scope as.
    pub view_as: BTreeSet<RoleId>,
}

impl Allowances {
    /// The roles of a kind of allowance.
    pub(super) const fn of(&mut self, kind: AllowanceKind) -> &mut BTreeSet<RoleId> {
        match kind {
            AllowanceKind::Grant => &mut self.grant,
            AllowanceKind::Override => &mut self.r#override,
            AllowanceKind::ViewAs => &mut self.view_as,
        }
    }

    /// Every pair of a kind and a role.
    fn pairs(&self) -> impl Iterator<Item = (&'static str, RoleId)> {
        let of = |kind: AllowanceKind, roles: &BTreeSet<RoleId>| {
            roles
                .iter()
                .map(|role| (kind.as_str(), *role))
                .collect::<Vec<_>>()
        };
        [
            of(AllowanceKind::Grant, &self.grant),
            of(AllowanceKind::Override, &self.r#override),
            of(AllowanceKind::ViewAs, &self.view_as),
        ]
        .into_iter()
        .flatten()
    }
}

/// What changes of a role; what is absent stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct RoleChange {
    /// Its short name, unique in its campus whatever its case.
    pub short_name: Option<String>,
    /// The kinds of scope where it may be granted; the grants there are stay.
    pub kinds: Option<Vec<ScopeKind>>,
    /// The roles it may act on, all of them.
    pub allowances: Option<Allowances>,
    /// The value it gives each permission named; null takes the value away, so the role does not allow it.
    pub values: BTreeMap<String, Option<Value>>,
    /// Whether whoever holds it must sign in with a second factor.
    pub second_factor_required: Option<bool>,
}

/// The kinds of scope a role is granted in, each once: at least one.
pub(super) fn some_kinds(kinds: &[ScopeKind]) -> Result<Vec<ScopeKind>> {
    let mut kinds = kinds.to_vec();
    kinds.sort_by_key(|kind| kind.as_str());
    kinds.dedup();
    if kinds.is_empty() {
        return Err(Error::validation(
            "access.role_invalid",
            vec![FieldError::new("kinds", "required")],
        ));
    }
    Ok(kinds)
}

impl Access {
    /// Changes a role, all of it or nothing, and answers its version. Nothing is recorded nor told for what was
    /// already so.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `access.role.manage`, `precondition_failed` (`access.role_changed`) when the role is
    /// no longer the one of `version`, `validation` for what does not do, `not_found` for an unknown permission,
    /// `conflict` for a name another role has, for a permission an administrator may not lose and when it would leave
    /// the campus without anyone to manage it.
    pub async fn change_role(
        &self,
        actor: &Actor,
        role: RoleId,
        version: Option<i32>,
        change: &RoleChange,
    ) -> Result<i32> {
        let mut tx = self.db.begin().await?;
        let (campus, before) = self.role_to_change_in(&mut tx, actor, role, version).await?;
        let managed = self.managed_from(&mut tx, &[campus]).await?;
        let mut told = Vec::new();
        if let Some(name) = &change.short_name {
            told.extend(self.rename_role_in(&mut tx, campus, role, name).await?);
        }
        if let Some(kinds) = &change.kinds {
            told.extend(self.move_role_kinds_in(&mut tx, role, kinds).await?);
        }
        if let Some(allowances) = &change.allowances {
            told.extend(self.allow_role_in(&mut tx, campus, role, allowances).await?);
        }
        if !change.values.is_empty() {
            told.extend(self.set_role_values_in(&mut tx, role, &change.values).await?);
        }
        if let Some(required) = change.second_factor_required {
            told.extend(self.ask_second_factor_in(&mut tx, role, required).await?);
        }
        if told.is_empty() {
            return Ok(before);
        }
        self.ensure_still_managed(&mut tx, &managed).await?;
        for (what, was, is) in told {
            self.record(
                &mut tx,
                principal(actor),
                "role",
                &role.to_string(),
                Some(json!({ what: was })),
                Some(json!({ what: is })),
            )
            .await?;
            let payload = json!({ "before": was, "value": is });
            self.tell_role(&mut tx, actor, campus, role, what, payload)
                .await?;
        }
        let version = self.bump_role_in(&mut tx, role).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(version)
    }

    /// Gives a role a value for a permission, or takes it away with `None`, whatever its version.
    ///
    /// # Errors
    ///
    /// As [`Access::change_role`].
    pub async fn set_role_value(
        &self,
        actor: &Actor,
        role: RoleId,
        permission: &str,
        value: Option<Value>,
    ) -> Result<()> {
        let change = RoleChange {
            values: BTreeMap::from([(permission.to_owned(), value)]),
            ..RoleChange::default()
        };
        self.change_role(actor, role, None, &change).await.map(drop)
    }

    /// Makes a role require a second factor from the people who hold it, or not, whatever its version.
    ///
    /// # Errors
    ///
    /// As [`Access::change_role`].
    pub async fn set_role_second_factor(&self, actor: &Actor, role: RoleId, required: bool) -> Result<()> {
        let change = RoleChange {
            second_factor_required: Some(required),
            ..RoleChange::default()
        };
        self.change_role(actor, role, None, &change).await.map(drop)
    }

    /// Gives a role back the values of the latest version of its template. Without `confirm` it only answers the
    /// differences; with it, it applies them.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `access.role.manage`, `precondition_failed` (`access.role_changed`) when the role is
    /// no longer the one of `version`, `conflict` when it would leave the campus without anyone to manage it.
    pub async fn reset_to_template(
        &self,
        actor: &Actor,
        role: RoleId,
        version: Option<i32>,
        confirm: bool,
    ) -> Result<Vec<RoleDifference>> {
        let mut tx = self.db.begin().await?;
        let (campus, _) = self.role_to_change_in(&mut tx, actor, role, version).await?;
        let differences = self.differences(&mut tx, role).await?;
        if !confirm || differences.is_empty() {
            return Ok(differences);
        }
        let managed = self.managed_from(&mut tx, &[campus]).await?;
        for difference in &differences {
            self.write_role_value_in(&mut tx, role, &difference.permission, difference.template)
                .await?;
        }
        sqlx::query(sql(format!(
            "update {role} r set template_id = (select n.id from {template} n join {template} o on o.code = n.code
                 where o.id = r.template_id order by n.version desc limit 1) where r.id = $1",
            role = self.table("role"),
            template = self.table("role_template"),
        )))
        .bind(role.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.ensure_still_managed(&mut tx, &managed).await?;
        self.record(
            &mut tx,
            principal(actor),
            "role",
            &role.to_string(),
            Some(json!(differences)),
            Some(json!("reset to template")),
        )
        .await?;
        let changed = json!({ "permissions": differences });
        self.tell_role(&mut tx, actor, campus, role, "template", changed)
            .await?;
        self.bump_role_in(&mut tx, role).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(differences)
    }

    /// Deletes a role nobody holds, with its values, its overrides and the grants of it that ended, whose history is
    /// kept.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `access.role.manage`, `precondition_failed` (`access.role_changed`) when the role is
    /// no longer the one of `version`, `conflict` for the role a campus has from each template
    /// (`access.role_is_standard`), while someone holds it or will (`access.role_has_grants`, with how many), and while
    /// something of a module needs it (`access.role_in_use`, with the module).
    pub async fn delete_role(&self, actor: &Actor, role: RoleId, version: Option<i32>) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let (campus, _) = self.role_to_change_in(&mut tx, actor, role, version).await?;
        let row = sqlx::query(sql(format!(
            "select r.short_name, t.code as template, {standard} as standard,
                    (select count(*) from {grant} g where g.role_id = r.id
                         and (g.valid_until is null or g.valid_until > $2)) as held
             from {role} r join {template} t on t.id = r.template_id where r.id = $1",
            standard = self.standard_role(),
            grant = self.table("grant"),
            role = self.table("role"),
            template = self.table("role_template"),
        )))
        .bind(role.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if row.get("standard") {
            return Err(Error::conflict("access.role_is_standard"));
        }
        let held: i64 = row.get("held");
        if held > 0 {
            return Err(Error::conflict("access.role_has_grants").with_param("count", held.to_string()));
        }
        for statement in [
            format!("delete from {} where role_id = $1", self.table("grant")),
            format!("delete from {} where id = $1", self.table("role")),
        ] {
            sqlx::query(sql(statement))
                .bind(role.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(|error| self.in_use(error))?;
        }
        let (short_name, template): (String, String) = (row.get("short_name"), row.get("template"));
        let was = json!({ "short_name": short_name, "template": template });
        self.record(
            &mut tx,
            principal(actor),
            "role",
            &role.to_string(),
            Some(was),
            None,
        )
        .await?;
        let told = Told {
            code: ROLE_DELETED,
            scope: campus,
            actor: principal(actor),
            object: role.as_uuid(),
            payload: json!({ "role": role, "short_name": short_name, "template": template }),
        };
        self.tell(&mut tx, told).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Whether a role `r` made from a template `t` is the one its campus has from it: the oldest, which modules find by
    /// the template.
    pub(super) fn standard_role(&self) -> String {
        format!(
            "not exists (select 1 from {} o join {} ot on ot.id = o.template_id where o.campus_id = r.campus_id
                 and ot.code = t.code and (o.created_at, o.id) < (r.created_at, r.id))",
            self.table("role"),
            self.table("role_template")
        )
    }

    /// The name of a role, once it is known that it does and that no other role of the campus has it; two requests that
    /// take the same name wait for each other.
    pub(super) async fn free_role_name_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        role: Option<RoleId>,
        name: &str,
    ) -> Result<String> {
        let name = name.trim();
        let problem = match name.chars().count() {
            0 => Some("required"),
            length if length > LONGEST_NAME => Some("length"),
            _ => None,
        };
        if let Some(problem) = problem {
            return Err(Error::validation(
                "access.role_invalid",
                vec![FieldError::new("short_name", problem)],
            ));
        }
        sqlx::query(sql(format!(
            "select 1 from {} where id = $1 for no key update",
            self.table("scope")
        )))
        .bind(campus.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let taken: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where campus_id = $1 and lower(short_name) = lower($2)
                 and id is distinct from $3)",
            self.table("role")
        )))
        .bind(campus.as_uuid())
        .bind(name)
        .bind(role.map(|r| r.as_uuid()))
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        if taken {
            return Err(Error::conflict("access.role_name_taken").with_param("short_name", name));
        }
        Ok(name.to_owned())
    }

    /// The campus and the version of a role someone is about to change, which nobody else changes until the
    /// transaction ends.
    async fn role_to_change_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        role: RoleId,
        version: Option<i32>,
    ) -> Result<(ScopeId, i32)> {
        let row = sqlx::query(sql(format!(
            "select campus_id, version from {} where id = $1 for update",
            self.table("role")
        )))
        .bind(role.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("access.role_not_found"))?;
        let campus = ScopeId::from_uuid(row.get("campus_id"));
        let may = self
            .evaluate(&mut *conn, actor, ROLE_MANAGE, campus, false)
            .await?;
        if !may.allowed {
            return Err(Error::permission_denied("access.denied").with_param("permission", ROLE_MANAGE));
        }
        let stored: i32 = row.get("version");
        if version.is_some_and(|version| version != stored) {
            return Err(Error::new(ErrorKind::PreconditionFailed, "access.role_changed")
                .with_param("version", stored.to_string()));
        }
        Ok((campus, stored))
    }

    /// Moves the version of a role on.
    async fn bump_role_in(&self, conn: &mut PgConnection, role: RoleId) -> Result<i32> {
        sqlx::query_scalar(sql(format!(
            "update {} set version = version + 1 where id = $1 returning version",
            self.table("role")
        )))
        .bind(role.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Gives a role another name.
    async fn rename_role_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        role: RoleId,
        name: &str,
    ) -> Result<Option<Changed>> {
        let name = self
            .free_role_name_in(&mut *conn, campus, Some(role), name)
            .await?;
        let before: String = sqlx::query_scalar(sql(format!(
            "update {roles} r set short_name = $2 from {roles} o where r.id = $1 and o.id = r.id returning o.short_name",
            roles = self.table("role")
        )))
        .bind(role.as_uuid())
        .bind(&name)
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(changed("short_name", &before, &name))
    }

    /// Sets the kinds of scope where a role may be granted.
    async fn move_role_kinds_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        kinds: &[ScopeKind],
    ) -> Result<Option<Changed>> {
        let kinds: Vec<&str> = some_kinds(kinds)?.iter().map(|kind| kind.as_str()).collect();
        let table = self.table("role_scope_kind");
        let before: Vec<String> = sqlx::query_scalar(sql(format!(
            "select kind from {table} where role_id = $1 order by kind collate \"C\""
        )))
        .bind(role.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for statement in [
            format!("delete from {table} where role_id = $1 and kind <> all($2)"),
            format!(
                "insert into {table} (role_id, kind) select $1, unnest($2::text[]) on conflict do nothing"
            ),
        ] {
            sqlx::query(sql(statement))
                .bind(role.as_uuid())
                .bind(&kinds)
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
        }
        Ok(changed("kinds", &before, &kinds))
    }

    /// Sets the roles a role may act on, each of its own campus.
    async fn allow_role_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        role: RoleId,
        allowances: &Allowances,
    ) -> Result<Option<Changed>> {
        let before = self
            .allowances_of_in(&mut *conn, &[role])
            .await?
            .remove(&role)
            .unwrap_or_default();
        let (kinds, targets): (Vec<&str>, Vec<uuid::Uuid>) = allowances
            .pairs()
            .map(|(kind, target)| (kind, target.as_uuid()))
            .unzip();
        let elsewhere: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from unnest($1::uuid[]) as target (id)
                 where not exists (select 1 from {} r where r.id = target.id and r.campus_id = $2))",
            self.table("role")
        )))
        .bind(&targets)
        .bind(campus.as_uuid())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if elsewhere {
            return Err(Error::validation(
                "access.role_of_another_campus",
                vec![FieldError::new("allowances", "campus")],
            ));
        }
        let table = self.table("role_allowance");
        for statement in [
            format!(
                "delete from {table} where role_id = $1
                 and (kind, target_role_id) not in (select * from unnest($2::text[], $3::uuid[]))"
            ),
            format!(
                "insert into {table} (role_id, kind, target_role_id)
                 select $1, t.kind, t.target from unnest($2::text[], $3::uuid[]) as t (kind, target)
                 on conflict do nothing"
            ),
        ] {
            sqlx::query(sql(statement))
                .bind(role.as_uuid())
                .bind(&kinds)
                .bind(&targets)
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
        }
        Ok(changed("allowances", &before, allowances))
    }

    /// The roles each of some roles may act on.
    pub(super) async fn allowances_of_in(
        &self,
        conn: &mut PgConnection,
        roles: &[RoleId],
    ) -> Result<BTreeMap<RoleId, Allowances>> {
        let ids: Vec<uuid::Uuid> = roles.iter().map(RoleId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select role_id, target_role_id, kind from {} where role_id = any($1)",
            self.table("role_allowance")
        )))
        .bind(&ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut found: BTreeMap<RoleId, Allowances> = BTreeMap::new();
        for row in rows {
            let kind = match row.get::<&str, _>("kind") {
                "grant" => AllowanceKind::Grant,
                "override" => AllowanceKind::Override,
                _ => AllowanceKind::ViewAs,
            };
            found
                .entry(RoleId::from_uuid(row.get("role_id")))
                .or_default()
                .of(kind)
                .insert(RoleId::from_uuid(row.get("target_role_id")));
        }
        Ok(found)
    }

    /// Sets the values a role gives some permissions.
    async fn set_role_values_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        values: &BTreeMap<String, Option<Value>>,
    ) -> Result<Option<Changed>> {
        let codes: Vec<&str> = values.keys().map(String::as_str).collect();
        let rows = sqlx::query(sql(format!(
            "select p.code, p.retired_at is not null as retired, v.value from {} p
             left join {} v on v.permission_code = p.code and v.role_id = $1 where p.code = any($2)",
            self.table("permission"),
            self.table("role_permission")
        )))
        .bind(role.as_uuid())
        .bind(&codes)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut there: BTreeMap<String, (bool, Option<Value>)> = BTreeMap::new();
        for row in rows {
            let value: Option<String> = row.get("value");
            there.insert(
                row.get("code"),
                (row.get("retired"), value.map(|v| v.parse()).transpose()?),
            );
        }
        let (mut was, mut is) = (BTreeMap::new(), BTreeMap::new());
        for (permission, value) in values {
            let before = match there.get(permission) {
                Some((retired, before)) if !retired || value.is_none() => *before,
                _ => {
                    return Err(Error::not_found("access.permission_not_found")
                        .with_param("permission", permission.clone()));
                }
            };
            if *value != Some(Value::Allow) && self.protected_in(&mut *conn, role, permission).await? {
                return Err(Error::conflict("access.permission_protected")
                    .with_param("permission", permission.clone()));
            }
            if before == *value {
                continue;
            }
            self.write_role_value_in(&mut *conn, role, permission, *value)
                .await?;
            was.insert(permission, before);
            is.insert(permission, *value);
        }
        Ok(changed("permissions", &was, &is))
    }

    /// Writes the value a role gives a permission, or takes it away.
    async fn write_role_value_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        permission: &str,
        value: Option<Value>,
    ) -> Result<()> {
        let table = self.table("role_permission");
        match value {
            Some(value) => sqlx::query(sql(format!(
                "insert into {table} (role_id, permission_code, value) values ($1, $2, $3)
                 on conflict (role_id, permission_code) do update set value = excluded.value"
            )))
            .bind(role.as_uuid())
            .bind(permission)
            .bind(value.as_str()),
            None => sqlx::query(sql(format!(
                "delete from {table} where role_id = $1 and permission_code = $2"
            )))
            .bind(role.as_uuid())
            .bind(permission),
        }
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Sets whether a role asks for a second factor.
    async fn ask_second_factor_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        required: bool,
    ) -> Result<Option<Changed>> {
        let before: bool = sqlx::query_scalar(sql(format!(
            "update {roles} r set second_factor_required = $2 from {roles} o where r.id = $1 and o.id = r.id
             returning o.second_factor_required",
            roles = self.table("role")
        )))
        .bind(role.as_uuid())
        .bind(required)
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(changed("second_factor", &before, &required))
    }

    /// Why a role could not be deleted: something of a module needs it.
    fn in_use(&self, error: sqlx::Error) -> Error {
        let schema = error
            .as_database_error()
            .filter(|e| e.is_foreign_key_violation())
            .and_then(|e| e.try_downcast_ref::<PgDatabaseError>())
            .and_then(PgDatabaseError::schema)
            .map(str::to_owned);
        match schema {
            Some(schema) => {
                let prefix = self.db.prefix().to_string();
                let module = schema.strip_prefix(&prefix).unwrap_or(&schema);
                Error::conflict("access.role_in_use").with_param("module", module)
            }
            None => kampus_db::classify(error),
        }
    }
}

/// A part of a role that changed: which, how it was and how it is.
type Changed = (&'static str, serde_json::Value, serde_json::Value);

/// What changed of a part of a role, when something did.
fn changed(what: &'static str, was: &impl Serialize, is: &impl Serialize) -> Option<Changed> {
    let (was, is) = (json!(was), json!(is));
    (was != is).then_some((what, was, is))
}
