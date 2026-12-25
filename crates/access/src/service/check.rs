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

//! The permission check and its explanation.
//!
//! 1. An undeclared or retired permission fails; an inactive principal fails.
//! 2. A write in a frozen scope or below fails; "view as" never writes and stays in its scope.
//! 3. The active grants of the actor on the scope and its ancestors count.
//! 4. For each granted role, a `forbid` of an override from the scope up to its campus, or of the role itself,
//!    stays whatever a lower scope sets; otherwise the value is the first override, or the role's own value. Guests
//!    and visitors never get a write or a risky permission.
//! 5. Any `forbid` fails; otherwise one `allow` passes.
//! 6. In a request made with an API token, the account of the token needs the token to carry the permission too.
//!
//! A check takes two queries whatever the depth of the scope and the roles of the actor, and the same two check many
//! scopes at once.

use std::collections::BTreeMap;

use kampus_common::{Error, Result};
use serde::Serialize;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::acting::carried_by_token;
use crate::model::PermissionKind;
use crate::permissions::GUEST_TEMPLATE;
use crate::{Access, Actor, GrantId, RoleId, ScopeId, Value, sql};

/// How one granted role was evaluated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct GrantEvaluation {
    /// The grant, absent for the implicit roles of visitors and "view as".
    pub grant: Option<GrantId>,
    /// The role.
    pub role: RoleId,
    /// Where the role is held.
    pub scope: ScopeId,
    /// The value found, if any.
    pub value: Option<Value>,
    /// The scope of the override that gave the value; absent when it is the role's own value.
    pub set_at: Option<ScopeId>,
}

/// The result of a check, with its explanation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Decision {
    /// Whether the actor may.
    pub allowed: bool,
    /// Why: `allowed`, `no_allow`, `forbidden`, `guest_limit`, `frozen_scope`, `inactive_account`,
    /// `view_as_limit`, `token_scope` or `unknown_permission`.
    pub rule: &'static str,
    /// The permission checked.
    pub permission: String,
    /// The roles considered and their values.
    pub grants: Vec<GrantEvaluation>,
}

impl Decision {
    /// A decision that refuses without looking at any role.
    fn refuse(permission: &str, rule: &'static str) -> Self {
        Self {
            allowed: false,
            rule,
            permission: permission.to_owned(),
            grants: Vec::new(),
        }
    }
}

/// What the declaration of a permission and the account of the actor say, whatever the scope.
pub(super) struct Declared {
    /// Read or write.
    pub(super) kind: PermissionKind,
    /// Whether it has any risk.
    pub(super) risky: bool,
    /// Whether the account behind the actor is active; a visitor has none.
    pub(super) active: bool,
}

/// A role the actor holds on the path of a scope, with the values the permission has for it there.
pub(super) struct Held {
    /// The grant, if it is one.
    grant: Option<GrantId>,
    /// The role.
    role: RoleId,
    /// Where it is held.
    scope: ScopeId,
    /// Whether it is a guest role.
    guest: bool,
    /// The value of the role itself.
    own: Option<Value>,
    /// The override that counts, up to the campus: a `forbid` wherever it is set, otherwise the nearest one.
    set: Option<(Value, ScopeId)>,
}

impl Held {
    /// The value of the permission for the role, and where an override set it. A `forbid` cannot be allowed again by
    /// a lower scope, neither one an override sets nor the role's own.
    fn value(&self) -> (Option<Value>, Option<ScopeId>) {
        match self.set {
            Some((Value::Forbid, scope)) => (Some(Value::Forbid), Some(scope)),
            _ if self.own == Some(Value::Forbid) => (self.own, None),
            Some((value, scope)) => (Some(value), Some(scope)),
            None => (self.own, None),
        }
    }
}

/// What a check reads of one scope.
pub(super) struct Facts {
    /// Whether the scope or one above it is frozen.
    pub(super) frozen: bool,
    /// Whether the API token of the request carries the permission there; always without one.
    pub(super) carried: bool,
    /// The roles the actor holds on its path, nearest first.
    pub(super) held: Vec<Held>,
}

/// `Ok` when the decision allows; otherwise `permission_denied` naming the permission and the deciding rule, or
/// `access.token_scope` when the token of the request does not carry it.
fn allowed(decision: &Decision, permission: &str) -> Result<()> {
    if decision.allowed {
        Ok(())
    } else if decision.rule == "token_scope" {
        Err(Error::permission_denied("access.token_scope").with_param("permission", permission))
    } else {
        Err(Error::permission_denied("access.denied")
            .with_param("permission", permission)
            .with_param("rule", decision.rule))
    }
}

impl Access {
    /// Checks whether an actor may do something in a scope, and explains why.
    ///
    /// # Errors
    ///
    /// A `not_found` error for an unknown scope, an `unavailable` error when the database fails.
    pub async fn check(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<Decision> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.evaluate(&mut conn, actor, permission, scope, false).await
    }

    /// Checks on a connection the caller holds, such as the transaction of a change: a change never holds one
    /// connection while it waits for another, which would starve the pool under load, and the check sees what the
    /// change locked.
    ///
    /// # Errors
    ///
    /// As [`Access::check`].
    pub async fn check_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
    ) -> Result<Decision> {
        self.evaluate(conn, actor, permission, scope, false).await
    }

    /// Fails with `permission_denied` unless the actor may, checked on a connection the caller holds.
    ///
    /// # Errors
    ///
    /// As [`Access::require`].
    pub async fn require_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
    ) -> Result<()> {
        allowed(
            &self.evaluate(conn, actor, permission, scope, false).await?,
            permission,
        )
    }

    /// As [`Access::require_while_frozen`], on a connection the caller holds.
    ///
    /// # Errors
    ///
    /// As [`Access::require`].
    pub async fn require_while_frozen_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
    ) -> Result<()> {
        allowed(
            &self.evaluate(conn, actor, permission, scope, true).await?,
            permission,
        )
    }

    /// Fails with `permission_denied` unless the actor may.
    ///
    /// # Errors
    ///
    /// `permission_denied` naming the permission and the deciding rule, or the errors of [`Access::check`].
    pub async fn require(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<()> {
        allowed(&self.check(actor, permission, scope).await?, permission)
    }

    /// Fails with `permission_denied` unless the actor may, checked as if the scope were not frozen: for reading what only
    /// who changes a scope sees, and for the changes that take it out of its frozen state, such as bringing an archived
    /// course back.
    ///
    /// # Errors
    ///
    /// As [`Access::require`].
    pub async fn require_while_frozen(&self, actor: &Actor, permission: &str, scope: ScopeId) -> Result<()> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        allowed(
            &self.evaluate(&mut conn, actor, permission, scope, true).await?,
            permission,
        )
    }

    /// Evaluates a check on a connection, so it can run inside the transaction of a change.
    /// `ignore_frozen` lets unfreezing be checked as if the scope were open.
    pub(crate) async fn evaluate(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
        ignore_frozen: bool,
    ) -> Result<Decision> {
        let carried = carried_by_token(actor, permission);
        self.evaluate_carried(
            conn,
            actor,
            permission,
            scope,
            (ignore_frozen, carried.as_deref()),
        )
        .await
    }

    /// Evaluates a check, as if the scope were not frozen when asked, with the scopes where the token of the request
    /// carries the permission; none without a token.
    pub(super) async fn evaluate_carried(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scope: ScopeId,
        (ignore_frozen, carried): (bool, Option<&[ScopeId]>),
    ) -> Result<Decision> {
        let Some(declared) = self.declared(conn, actor, permission).await? else {
            return Ok(Decision::refuse(permission, "unknown_permission"));
        };
        let facts = self
            .facts(conn, actor, permission, &[scope], carried)
            .await?
            .remove(&scope)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?;
        Ok(decide(actor, permission, &declared, &facts, ignore_frozen))
    }

    /// Whether a declared permission is allowed in each of some scopes, read at once, as if none were frozen when asked;
    /// a scope that does not exist is left out.
    pub(super) async fn allowed_in_each(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        declared: &Declared,
        scopes: &[ScopeId],
        ignore_frozen: bool,
    ) -> Result<Vec<(ScopeId, bool)>> {
        let carried = carried_by_token(actor, permission);
        Ok(self
            .facts(conn, actor, permission, scopes, carried.as_deref())
            .await?
            .iter()
            .map(|(scope, facts)| {
                let decision = decide(actor, permission, declared, facts, ignore_frozen);
                (*scope, decision.allowed)
            })
            .collect())
    }

    /// The declaration of a permission with the state of the account of the actor, or `None` when it is undeclared or
    /// retired, which is reported.
    pub(super) async fn declared(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
    ) -> Result<Option<Declared>> {
        let principal = match actor {
            Actor::Principal(p) | Actor::ViewAs(p, _) => Some(p.as_uuid()),
            Actor::Visitor(_) => None,
        };
        let row = sqlx::query(sql(format!(
            "select kind, cardinality(risks) > 0 as risky,
                    ($2::uuid is null or exists (select 1 from {} where id = $2 and active)) as active
             from {} where code = $1 and retired_at is null",
            self.table("principal"),
            self.table("permission")
        )))
        .bind(permission)
        .bind(principal)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        if row.is_none() {
            tracing::warn!(permission, "check of an undeclared or retired permission");
        }
        Ok(row.map(|row| Declared {
            kind: if row.get::<String, _>("kind") == "write" {
                PermissionKind::Write
            } else {
                PermissionKind::Read
            },
            risky: row.get("risky"),
            active: row.get("active"),
        }))
    }

    /// What a check reads of each of some scopes, in one query: the roles the actor holds on the path of the scope
    /// (the active grants of a principal, the guest roles of a visitor in its campus, the role of an open "view as"
    /// session) with their values, whether the path is frozen and whether the token carries the permission on it. A
    /// scope that does not exist is left out.
    ///
    /// The `offset 0` has the path of each scope read first, which is a few rows. Without it the database may start from
    /// the roles held and read every scope below each, which is every account of the campus for a role held in the campus.
    async fn facts(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scopes: &[ScopeId],
        carried: Option<&[ScopeId]>,
    ) -> Result<BTreeMap<ScopeId, Facts>> {
        let (principal, session, visitor) = match *actor {
            Actor::Principal(principal) => (Some(principal.as_uuid()), None, None),
            Actor::ViewAs(principal, session) => (None, Some((session.as_uuid(), principal.as_uuid())), None),
            Actor::Visitor(campus) => (None, None, Some(campus.as_uuid())),
        };
        let asked: Vec<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        let carried: Option<Vec<uuid::Uuid>> = carried.map(|c| c.iter().map(ScopeId::as_uuid).collect());
        let rows = sqlx::query(sql(format!(
            "with held as materialized (
                 select g.id as grant_id, g.role_id, g.scope_id from {grant} g
                 where g.principal_id = $3 and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
                 union all
                 select null, v.role_id, v.scope_id from {view_as} v
                 where v.id = $5 and v.principal_id = $6 and v.ended_at is null and v.expires_at > $4
                 union all
                 select null, r.id, r.campus_id from {role} r join {template} t on t.id = r.template_id
                 where t.code = $8 and r.campus_id = $7
             ),
             asked as (
                 select s.id, s.campus_id,
                     exists (select 1 from {closure} c join {scope} a on a.id = c.ancestor_id
                         where c.descendant_id = s.id and a.frozen) as frozen,
                     ($9::uuid[] is null or exists (select 1 from {closure} c
                         where c.descendant_id = s.id and c.ancestor_id = any($9))) as carried
                 from {scope} s where s.id = any($1)
             )
             select a.id, a.frozen, a.carried, h.grant_id, h.role_id, h.scope_id, h.guest, h.own,
                 o.value as set_value, o.scope_id as set_at
             from asked a
             left join lateral (
                 select x.grant_id, x.role_id, x.scope_id, c.depth, t.code = $8 as guest,
                     (select p.value from {own} p where p.role_id = x.role_id and p.permission_code = $2) as own
                 from (select u.ancestor_id, u.depth from {closure} u where u.descendant_id = a.id offset 0) c
                 join held x on x.scope_id = c.ancestor_id
                 join {role} r on r.id = x.role_id join {template} t on t.id = r.template_id
             ) h on true
             left join lateral (
                 select v.value, v.scope_id from {closure} c
                 join {overrides} v on v.scope_id = c.ancestor_id and v.role_id = h.role_id and v.permission_code = $2
                 join {scope} s on s.id = v.scope_id
                 where c.descendant_id = a.id and (a.campus_id is null or s.campus_id is not null)
                 order by v.value = 'forbid' desc, c.depth limit 1
             ) o on true
             order by a.id, h.depth, h.grant_id",
            grant = self.table("grant"),
            view_as = self.table("view_as_session"),
            role = self.table("role"),
            template = self.table("role_template"),
            own = self.table("role_permission"),
            overrides = self.table("permission_override"),
            scope = self.table("scope"),
            closure = self.table("scope_closure"),
        )))
        .bind(&asked)
        .bind(permission)
        .bind(principal)
        .bind(self.now().as_offset_date_time())
        .bind(session.map(|(id, _)| id))
        .bind(session.map(|(_, principal)| principal))
        .bind(visitor)
        .bind(GUEST_TEMPLATE)
        .bind(&carried)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut facts: BTreeMap<ScopeId, Facts> = BTreeMap::new();
        for row in &rows {
            let of = facts
                .entry(ScopeId::from_uuid(row.get("id")))
                .or_insert_with(|| Facts {
                    frozen: row.get("frozen"),
                    carried: row.get("carried"),
                    held: Vec::new(),
                });
            if let Some(role) = row.get::<Option<uuid::Uuid>, _>("role_id") {
                of.held.push(held(row, RoleId::from_uuid(role))?);
            }
        }
        Ok(facts)
    }
}

/// A role held, from a row of what a check reads.
pub(super) fn held(row: &PgRow, role: RoleId) -> Result<Held> {
    let value = |column: &str| {
        row.get::<Option<String>, _>(column)
            .map(|v| v.parse::<Value>())
            .transpose()
    };
    let id = |column: &str| row.get::<Option<uuid::Uuid>, _>(column);
    Ok(Held {
        grant: id("grant_id").map(GrantId::from_uuid),
        role,
        scope: ScopeId::from_uuid(row.get("scope_id")),
        guest: row.get("guest"),
        own: value("own")?,
        set: value("set_value")?.zip(id("set_at").map(ScopeId::from_uuid)),
    })
}

/// Decides a check from what was read of its permission and its scope.
pub(super) fn decide(
    actor: &Actor,
    permission: &str,
    declared: &Declared,
    facts: &Facts,
    ignore_frozen: bool,
) -> Decision {
    let viewing = matches!(actor, Actor::ViewAs(..));
    let write = declared.kind == PermissionKind::Write;
    if viewing && (write || !declared.active || facts.held.is_empty()) {
        return Decision::refuse(permission, "view_as_limit");
    }
    if !declared.active {
        return Decision::refuse(permission, "inactive_account");
    }
    if !facts.carried {
        return Decision::refuse(permission, "token_scope");
    }
    if !ignore_frozen && write && facts.frozen {
        return Decision::refuse(permission, "frozen_scope");
    }
    let visitor = matches!(actor, Actor::Visitor(_));
    let limited = write || declared.risky;
    let grants: Vec<GrantEvaluation> = facts
        .held
        .iter()
        .map(|h| {
            let (value, set_at) = h.value();
            GrantEvaluation {
                grant: h.grant,
                role: h.role,
                scope: h.scope,
                value: value.filter(|_| !(limited && (visitor || h.guest))),
                set_at,
            }
        })
        .collect();
    let has = |value: Value| grants.iter().any(|g| g.value == Some(value));
    let (allowed, rule) = if has(Value::Forbid) {
        (false, "forbidden")
    } else if has(Value::Allow) {
        (true, "allowed")
    } else if limited && (visitor || facts.held.iter().any(|h| h.guest)) {
        (false, "guest_limit")
    } else {
        (false, "no_allow")
    };
    Decision {
        allowed,
        rule,
        permission: permission.to_owned(),
        grants,
    }
}
