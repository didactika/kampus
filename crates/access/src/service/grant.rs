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

//! Grants: who holds which role where. Every change is recorded and never leaves a
//! campus unmanaged.

use kampus_common::{Error, FieldError, Result, Timestamp};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::events::{GRANT_CREATED, GRANT_REMOVED};
use crate::permissions::{GRANT_CREATE, GRANT_DELETE};
use crate::service::history::Told;
use crate::service::role::principal;
use crate::{Access, Actor, AllowanceKind, GrantId, PrincipalId, RoleId, ScopeId, sql};

/// What giving a role answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Granted {
    /// The grant that holds.
    pub id: GrantId,
    /// Whether it is a new one, and not one there was.
    pub created: bool,
}

/// Who a new grant comes from.
enum Origin<'a> {
    /// A person, with the permission and the allowance.
    Manual(&'a Actor),
    /// A module that owns the grant, such as an enrolment.
    Module(&'a str),
}

impl Access {
    /// Grants a role to a principal in a scope, from now until `until`. Who already holds it there by hand keeps
    /// their grant, which ends when this one says; one that ended gives way to a new one.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `access.grant.create` or an allowance for the role, `validation` when the role
    /// cannot be granted in this kind of scope, for an end that is not to come and for an unknown principal,
    /// `conflict` when nobody could manage access in the campus once it ends.
    pub async fn grant(
        &self,
        actor: &Actor,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        until: Option<Timestamp>,
    ) -> Result<GrantId> {
        self.give(actor, role, scope, to, (None, until))
            .await
            .map(|granted| granted.id)
    }

    /// As [`Access::grant`], from `from` when it says (the start of the grant there is, or now, when absent), and says
    /// whether the grant is a new one.
    ///
    /// # Errors
    ///
    /// As [`Access::grant`].
    pub async fn give(
        &self,
        actor: &Actor,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        (from, until): (Option<Timestamp>, Option<Timestamp>),
    ) -> Result<Granted> {
        let mut tx = self.db.begin().await?;
        let granted = self
            .insert_grant_in(&mut tx, Origin::Manual(actor), role, scope, to, (from, until))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(granted)
    }

    /// Grants a role on behalf of a module, which owns the grant and is the only one to remove it.
    ///
    /// # Errors
    ///
    /// `validation` when the role cannot be granted in this kind of scope.
    pub async fn grant_for_module(
        &self,
        module: &str,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        until: Option<Timestamp>,
    ) -> Result<GrantId> {
        let mut tx = self.db.begin().await?;
        let id = self
            .grant_for_module_in(&mut tx, module, role, scope, to, until)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(id)
    }

    /// Grants a role on behalf of a module inside the caller's transaction, so the grant comes and goes
    /// with the change that causes it.
    ///
    /// # Errors
    ///
    /// As [`Access::grant_for_module`].
    pub async fn grant_for_module_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        until: Option<Timestamp>,
    ) -> Result<GrantId> {
        self.insert_grant_in(conn, Origin::Module(module), role, scope, to, (None, until))
            .await
            .map(|granted| granted.id)
    }

    /// Grants a role on behalf of a module inside the caller's transaction, valid from `from` (now when
    /// absent) until `until`, such as the period of an enrolment.
    ///
    /// # Errors
    ///
    /// As [`Access::grant_for_module`], and `validation` for an end before the start.
    #[allow(clippy::too_many_arguments, reason = "the grant and its period")]
    pub async fn grant_for_module_between_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        from: Option<Timestamp>,
        until: Option<Timestamp>,
    ) -> Result<GrantId> {
        self.insert_grant_in(conn, Origin::Module(module), role, scope, to, (from, until))
            .await
            .map(|granted| granted.id)
    }

    /// The role a campus has from a template since it was made, whatever others were made from it later.
    ///
    /// # Errors
    ///
    /// `not_found` when the campus has none.
    pub async fn campus_role_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        template: &str,
    ) -> Result<RoleId> {
        self.standard_role_in(conn, campus, template)
            .await?
            .ok_or_else(|| Error::not_found("access.role_not_found").with_param("template", template))
    }

    /// The role a campus has from a template since it was made, when it has one.
    pub(super) async fn standard_role_in(
        &self,
        conn: &mut PgConnection,
        campus: ScopeId,
        template: &str,
    ) -> Result<Option<RoleId>> {
        let role: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where campus_id = $1 and standard_of = $2",
            self.table("role")
        )))
        .bind(campus.as_uuid())
        .bind(template)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(role.map(RoleId::from_uuid))
    }

    /// Fails unless a role may be granted in a scope: in its kind, and in a scope of the campus of the role.
    pub(super) async fn require_assignable_in(
        &self,
        conn: &mut PgConnection,
        role: RoleId,
        scope: ScopeId,
    ) -> Result<()> {
        let path = self.path(&mut *conn, scope).await?;
        let kind = path[0].kind;
        let assignable: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where role_id = $1 and kind = $2)",
            self.table("role_scope_kind")
        )))
        .bind(role.as_uuid())
        .bind(kind.as_str())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if !assignable {
            return Err(Error::validation(
                "access.role_not_assignable",
                vec![FieldError::new("scope", "kind")],
            )
            .with_param("kind", kind.as_str()));
        }
        let role_campus = self.role_campus(&mut *conn, role).await?;
        if !path.iter().any(|s| s.id == role_campus) {
            return Err(Error::validation(
                "access.role_of_another_campus",
                vec![FieldError::new("role", "campus")],
            ));
        }
        Ok(())
    }

    /// Inserts a grant after its checks, inside the caller's transaction, valid from the first instant of the
    /// period (now when absent) until its second. A manual one there is already stays, with the end of the new one.
    async fn insert_grant_in(
        &self,
        tx: &mut PgConnection,
        origin: Origin<'_>,
        role: RoleId,
        scope: ScopeId,
        to: PrincipalId,
        (from, until): (Option<Timestamp>, Option<Timestamp>),
    ) -> Result<Granted> {
        let (origin_text, module, by) = match origin {
            Origin::Manual(actor) => {
                self.require_with_allowance(&mut *tx, actor, GRANT_CREATE, scope, role, AllowanceKind::Grant)
                    .await?;
                ("manual", None, principal(actor))
            }
            Origin::Module(module) => ("module", Some(module), None),
        };
        self.require_assignable_in(&mut *tx, role, scope).await?;
        let asked = (from, until);
        let from = from.unwrap_or_else(|| self.now());
        if until.is_some_and(|until| until <= from) {
            return Err(Error::validation(
                "access.grant_period",
                vec![FieldError::new("until", "after_from")],
            ));
        }
        if module.is_none()
            && let Some(there) = self.renew_grant_in(&mut *tx, by, role, scope, to, asked).await?
        {
            return Ok(Granted {
                id: there,
                created: false,
            });
        }
        let id = GrantId::generate();
        let inserted = sqlx::query(sql(format!(
            "insert into {} (id, role_id, scope_id, principal_id, origin, origin_module, valid_from, valid_until, granted_by)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             on conflict (role_id, scope_id, principal_id) where origin = 'manual' do nothing",
            self.table("grant")
        )))
        .bind(id.as_uuid())
        .bind(role.as_uuid())
        .bind(scope.as_uuid())
        .bind(to.as_uuid())
        .bind(origin_text)
        .bind(module)
        .bind(from.as_offset_date_time())
        .bind(until.map(|u| u.as_offset_date_time()))
        .bind(by.map(|b| b.as_uuid()))
        .execute(&mut *tx)
        .await
        .map_err(|error| ungrantable(kampus_db::classify(error)))?
        .rows_affected();
        if inserted == 0 {
            // Someone else gave the same role at the same time: theirs is there now.
            return self
                .renew_grant_in(&mut *tx, by, role, scope, to, asked)
                .await?
                .map(|id| Granted { id, created: false })
                .ok_or_else(|| Error::unavailable("access.grant_changing"));
        }
        let after =
            json!({ "role": role, "scope": scope, "principal": to, "origin": origin_text, "module": module });
        self.record(&mut *tx, by, "grant", &id.to_string(), None, Some(after))
            .await?;
        let told = Told {
            code: GRANT_CREATED,
            scope,
            actor: by,
            object: id.as_uuid(),
            payload: json!({
                "grant": id, "role": role, "scope": scope, "principal": to, "module": module,
                "valid_from": from, "valid_until": until,
            }),
        };
        self.tell(&mut *tx, told).await?;
        Ok(Granted { id, created: true })
    }

    /// Removes a manual grant: needs `access.grant.delete`; grants owned by a module are removed only by
    /// it; refused when it leaves the campus unmanaged.
    ///
    /// # Errors
    ///
    /// `permission_denied`, `conflict` for a module's grant or when it would leave the campus without anyone to manage it, `not_found` for an unknown grant.
    pub async fn revoke(&self, actor: &Actor, grant: GrantId) -> Result<()> {
        self.remove_grant(Some(actor), None, grant).await
    }

    /// Removes a grant a module owns.
    ///
    /// # Errors
    ///
    /// `conflict` when another module or a person owns it, when it would leave the campus without anyone to manage it.
    pub async fn revoke_for_module(&self, module: &str, grant: GrantId) -> Result<()> {
        self.remove_grant(None, Some(module), grant).await
    }

    /// Whether a principal holds a role now in a scope or in a scope above it, by any origin; for modules
    /// that ask someone of a role to decide something. An API token carries permissions and never the roles of its
    /// account.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn holds_role(&self, principal: PrincipalId, role: RoleId, scope: ScopeId) -> Result<bool> {
        if super::acting::limited(principal) {
            return Ok(false);
        }
        sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} g join {} c on c.ancestor_id = g.scope_id
             where c.descendant_id = $3 and g.principal_id = $1 and g.role_id = $2
                 and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4))",
            self.table("grant"),
            self.table("scope_closure")
        )))
        .bind(principal.as_uuid())
        .bind(role.as_uuid())
        .bind(scope.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Removes a grant a module owns inside the caller's transaction, so it goes together with what owns
    /// it, such as an enrolment.
    ///
    /// # Errors
    ///
    /// As [`Access::revoke_for_module`].
    pub async fn revoke_for_module_in(
        &self,
        conn: &mut PgConnection,
        module: &str,
        grant: GrantId,
    ) -> Result<()> {
        self.remove_grant_in(conn, None, Some(module), grant).await
    }

    /// Fails unless the actor holds `permission` in the scope and one of its roles may grant `role`.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission (`access.denied`) or the allowance (`access.no_allowance`).
    pub async fn require_may_grant(
        &self,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
        role: RoleId,
    ) -> Result<()> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.require_with_allowance(&mut conn, actor, permission, scope, role, AllowanceKind::Grant)
            .await
    }

    /// Removes a grant after its checks.
    async fn remove_grant(&self, actor: Option<&Actor>, module: Option<&str>, grant: GrantId) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.remove_grant_in(&mut tx, actor, module, grant).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Removes a grant after its checks, inside a transaction.
    async fn remove_grant_in(
        &self,
        tx: &mut PgConnection,
        actor: Option<&Actor>,
        module: Option<&str>,
        grant: GrantId,
    ) -> Result<()> {
        let row = sqlx::query(sql(format!(
            "select scope_id, origin_module, role_id, principal_id from {} where id = $1",
            self.table("grant")
        )))
        .bind(grant.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("access.grant_not_found"))?;
        let scope = ScopeId::from_uuid(row.get("scope_id"));
        let owner: Option<String> = row.get("origin_module");
        match (actor, module) {
            (Some(actor), _) => {
                if let Some(owner) = owner {
                    return Err(Error::conflict("access.grant_owned_by_module").with_param("module", owner));
                }
                if !self
                    .evaluate(&mut *tx, actor, GRANT_DELETE, scope, false)
                    .await?
                    .allowed
                {
                    return Err(
                        Error::permission_denied("access.denied").with_param("permission", GRANT_DELETE)
                    );
                }
            }
            (None, module) => {
                if owner.as_deref() != module {
                    return Err(Error::conflict("access.grant_not_owned")
                        .with_param("module", module.unwrap_or_default()));
                }
            }
        }
        let managed = self.managed_from(&mut *tx, &[scope]).await?;
        sqlx::query(sql(format!("delete from {} where id = $1", self.table("grant"))))
            .bind(grant.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        self.ensure_still_managed(&mut *tx, &managed).await?;
        let role = RoleId::from_uuid(row.get("role_id"));
        let from = PrincipalId::from_uuid(row.get("principal_id"));
        let before = json!({ "role": role, "scope": scope, "principal": from });
        self.record(
            &mut *tx,
            actor.and_then(principal),
            "grant",
            &grant.to_string(),
            Some(before),
            None,
        )
        .await?;
        let told = Told {
            code: GRANT_REMOVED,
            scope,
            actor: actor.and_then(principal),
            object: grant.as_uuid(),
            payload: json!({
                "grant": grant, "role": role, "scope": scope, "principal": from, "module": owner,
            }),
        };
        self.tell(&mut *tx, told).await
    }

    /// Requires a permission and an allowance of one of the actor's roles over the target role.
    pub(crate) async fn require_with_allowance(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
        target: RoleId,
        kind: AllowanceKind,
    ) -> Result<()> {
        let decision = self.evaluate(conn, actor, permission, scope, false).await?;
        if !decision.allowed {
            return Err(Error::permission_denied("access.denied")
                .with_param("permission", permission)
                .with_param("rule", decision.rule));
        }
        let roles: Vec<uuid::Uuid> = decision.grants.iter().map(|g| g.role.as_uuid()).collect();
        let allowed: bool = sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where role_id = any($1) and target_role_id = $2 and kind = $3)",
            self.table("role_allowance")
        )))
        .bind(&roles)
        .bind(target.as_uuid())
        .bind(kind.as_str())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        if allowed {
            Ok(())
        } else {
            Err(Error::permission_denied("access.no_allowance").with_param("kind", kind.as_str()))
        }
    }
}

/// What is wrong with a grant whose role, scope or principal was not there when it was written.
fn ungrantable(error: Error) -> Error {
    if error.code() != "db.foreign_key_violation" {
        return error;
    }
    let of = |column: &str| {
        error
            .params()
            .iter()
            .any(|(name, value)| name == "constraint" && value.contains(column))
    };
    if of("role_id") {
        Error::not_found("access.role_not_found")
    } else if of("scope_id") {
        Error::not_found("access.scope_not_found")
    } else {
        Error::validation(
            "access.principal_unknown",
            vec![FieldError::new("principal", "exists")],
        )
    }
}
