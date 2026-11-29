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
//! 4. For each granted role, the value is the first override from the scope up to its campus, otherwise
//!    the role's own value; guests and visitors never get a write or a risky permission.
//! 5. Any `forbid` fails; otherwise one `allow` passes.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kampus_common::{Error, Result};
use serde::Serialize;
use sqlx::{PgConnection, Row};

use crate::model::PermissionKind;
use crate::permissions::GUEST_TEMPLATE;
use crate::service::scope::PathScope;
use crate::{Access, Actor, GrantId, RoleId, ScopeId, ScopeKind, Value, sql};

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
    /// `view_as_limit` or `unknown_permission`.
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

/// Where a permission holds for an actor within a scope and below it, among the scopes of the kinds a list reads, as
/// it filters by it in its query: the scopes of those kinds where its answer may change, split by what a check there
/// answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Granting {
    /// The scope it was asked within.
    pub within: ScopeId,
    /// Where a check allows it: `within` when it does there, and scopes below it.
    pub allowed: BTreeSet<ScopeId>,
    /// The scopes below `within` where a check refuses it.
    pub denied: BTreeSet<ScopeId>,
}

impl Granting {
    /// Whether the permission holds in the last scope of a chain that goes down from just below `within`, each scope
    /// the parent of the next and of the kinds it was asked for: the deepest scope of the chain that either list
    /// names decides, and `within` when none does. It answers as a check there would.
    #[must_use]
    pub fn holds_along(&self, chain: &[ScopeId]) -> bool {
        chain
            .iter()
            .fold(self.allowed.contains(&self.within), |holds, scope| {
                if self.allowed.contains(scope) {
                    true
                } else if self.denied.contains(scope) {
                    false
                } else {
                    holds
                }
            })
    }
}

/// What a caller of [`Access::granting_in`] reads, as the scopes where an answer may change are looked for.
struct Reading<'a> {
    /// The kinds of scope it reads; no scope of another kind is looked for.
    kinds: &'a [ScopeKind],
    /// Whether the campuses below are looked for: campuses are read, and `within` is above them.
    campuses: bool,
    /// Whether the frozen categories below are looked for: the permission is a write, and categories are read.
    frozen: bool,
}

/// What a scope below can do to the answer of a check, where a grant adds a role or an override sets a value.
#[derive(Debug, Clone, Copy, Default)]
struct Turn {
    /// Whether a check may allow there what it refuses above.
    may_allow: bool,
    /// Whether a check may refuse there what it allows above.
    may_refuse: bool,
}

/// The declared facts of a permission.
struct Declared {
    /// Read or write.
    kind: PermissionKind,
    /// Whether it has any risk.
    risky: bool,
}

/// The values of a permission for the roles of a check.
struct RoleValues {
    /// For each role, the depth, scope and value of the nearest override.
    overrides: HashMap<uuid::Uuid, (i32, uuid::Uuid, Value)>,
    /// For each role, its own value.
    own: HashMap<uuid::Uuid, Value>,
    /// The roles made from the guest template.
    guests: Vec<uuid::Uuid>,
}

/// A role held by the actor for this check.
struct Held {
    /// The grant, if it is one.
    grant: Option<GrantId>,
    /// The role.
    role: RoleId,
    /// Where it is held.
    scope: ScopeId,
}

/// `Ok` when the decision allows, `permission_denied` naming the permission and the deciding rule otherwise.
fn allowed(decision: &Decision, permission: &str) -> Result<()> {
    if decision.allowed {
        Ok(())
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

    /// Fails with `permission_denied` unless the actor may, checked as if the scope were not frozen: for the
    /// changes that take a scope out of its frozen state, such as bringing an archived course back.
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
        let Some(declared) = self.declared(conn, permission).await? else {
            tracing::warn!(permission, "check of an undeclared or retired permission");
            return Ok(Decision::refuse(permission, "unknown_permission"));
        };
        let path = self.path(conn, scope).await?;
        self.evaluate_along(conn, actor, permission, &declared, &path, ignore_frozen)
            .await
    }

    /// Evaluates a check of a declared permission in the first scope of a path read already, so that several
    /// checks of one permission read its declaration once.
    async fn evaluate_along(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        declared: &Declared,
        path: &[PathScope],
        ignore_frozen: bool,
    ) -> Result<Decision> {
        let Some(held) = self.held(conn, actor, path, declared.kind).await? else {
            let rule = if matches!(actor, Actor::ViewAs(..)) {
                "view_as_limit"
            } else {
                "inactive_account"
            };
            return Ok(Decision::refuse(permission, rule));
        };
        if !ignore_frozen && declared.kind == PermissionKind::Write && path.iter().any(|s| s.frozen) {
            return Ok(Decision::refuse(permission, "frozen_scope"));
        }

        let values = self.role_values(conn, permission, &held, path).await?;
        let (overrides, own, guests) = (values.overrides, values.own, values.guests);

        let visitor = matches!(actor, Actor::Visitor(_));
        let limited = declared.kind == PermissionKind::Write || declared.risky;
        let grants: Vec<GrantEvaluation> = held
            .iter()
            .map(|h| {
                let key = h.role.as_uuid();
                let (value, set_at) = match overrides.get(&key) {
                    Some((_, scope, value)) => (Some(*value), Some(ScopeId::from_uuid(*scope))),
                    None => (own.get(&key).copied(), None),
                };
                let value = if limited && (visitor || guests.contains(&key)) {
                    None
                } else {
                    value
                };
                GrantEvaluation {
                    grant: h.grant,
                    role: h.role,
                    scope: h.scope,
                    value,
                    set_at,
                }
            })
            .collect();

        let (allowed, rule) = if grants.iter().any(|g| g.value == Some(Value::Forbid)) {
            (false, "forbidden")
        } else {
            {
                let allowed = grants.iter().any(|g| g.value == Some(Value::Allow));
                (allowed, if allowed { "allowed" } else { "no_allow" })
            }
        };
        let rule = if !allowed
            && limited
            && (visitor || grants.iter().any(|g| guests.contains(&g.role.as_uuid())))
            && rule == "no_allow"
        {
            "guest_limit"
        } else {
            rule
        };
        Ok(Decision {
            allowed,
            rule,
            permission: permission.to_owned(),
            grants,
        })
    }

    /// The values of a permission for the held roles: the nearest override up to the campus, the roles'
    /// own values, and which roles are guest roles.
    async fn role_values(
        &self,
        conn: &mut PgConnection,
        permission: &str,
        held: &[Held],
        path: &[PathScope],
    ) -> Result<RoleValues> {
        let roles: Vec<uuid::Uuid> = held.iter().map(|h| h.role.as_uuid()).collect();
        let campus_depth = path
            .iter()
            .find(|s| s.kind == ScopeKind::Campus)
            .map_or(i32::MAX, |s| s.depth);
        let reachable: Vec<uuid::Uuid> = path
            .iter()
            .filter(|s| s.depth <= campus_depth)
            .map(|s| s.id.as_uuid())
            .collect();
        let depth_of: HashMap<uuid::Uuid, i32> = path.iter().map(|s| (s.id.as_uuid(), s.depth)).collect();

        let mut overrides: HashMap<uuid::Uuid, (i32, uuid::Uuid, Value)> = HashMap::new();
        let rows = sqlx::query(sql(format!(
            "select scope_id, role_id, value from {} where permission_code = $1 and role_id = any($2) and scope_id = any($3)",
            self.table("permission_override")
        )))
        .bind(permission)
        .bind(&roles)
        .bind(&reachable)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for row in rows {
            let (scope, role): (uuid::Uuid, uuid::Uuid) = (row.get("scope_id"), row.get("role_id"));
            let depth = depth_of.get(&scope).copied().unwrap_or(i32::MAX);
            let value: Value = row.get::<String, _>("value").parse()?;
            if overrides.get(&role).is_none_or(|(best, _, _)| depth < *best) {
                overrides.insert(role, (depth, scope, value));
            }
        }
        let own: HashMap<uuid::Uuid, Value> = sqlx::query(sql(format!(
            "select role_id, value from {} where permission_code = $1 and role_id = any($2)",
            self.table("role_permission")
        )))
        .bind(permission)
        .bind(&roles)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|row| Ok((row.get("role_id"), row.get::<String, _>("value").parse()?)))
        .collect::<Result<_>>()?;
        let guests: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select r.id from {} r join {} t on t.id = r.template_id where t.code = $1 and r.id = any($2)",
            self.table("role"),
            self.table("role_template")
        )))
        .bind(GUEST_TEMPLATE)
        .bind(&roles)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(RoleValues {
            overrides,
            own,
            guests,
        })
    }

    /// The declared facts of a permission, or `None` when it is undeclared or retired.
    async fn declared(&self, conn: &mut PgConnection, permission: &str) -> Result<Option<Declared>> {
        let row = sqlx::query(sql(format!(
            "select kind, cardinality(risks) > 0 as risky from {} where code = $1 and retired_at is null",
            self.table("permission")
        )))
        .bind(permission)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|row| Declared {
            kind: if row.get::<String, _>("kind") == "write" {
                PermissionKind::Write
            } else {
                PermissionKind::Read
            },
            risky: row.get("risky"),
        }))
    }

    /// The roles the actor holds on the path, or `None` when the actor may not act at all here.
    async fn held(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        path: &[PathScope],
        kind: PermissionKind,
    ) -> Result<Option<Vec<Held>>> {
        let ids: Vec<uuid::Uuid> = path.iter().map(|s| s.id.as_uuid()).collect();
        match *actor {
            Actor::Principal(principal) => {
                if !self.principal_active(conn, principal).await? {
                    return Ok(None);
                }
                let rows = sqlx::query(sql(format!(
                    "select id, role_id, scope_id from {} where principal_id = $1 and scope_id = any($2)
                     and valid_from <= $3 and (valid_until is null or valid_until > $3)",
                    self.table("grant")
                )))
                .bind(principal.as_uuid())
                .bind(&ids)
                .bind(self.now().as_offset_date_time())
                .fetch_all(conn)
                .await
                .map_err(kampus_db::classify)?;
                Ok(Some(
                    rows.iter()
                        .map(|row| Held {
                            grant: Some(GrantId::from_uuid(row.get("id"))),
                            role: RoleId::from_uuid(row.get("role_id")),
                            scope: ScopeId::from_uuid(row.get("scope_id")),
                        })
                        .collect(),
                ))
            }
            Actor::Visitor(campus) => {
                if !ids.contains(&campus.as_uuid()) {
                    return Ok(Some(Vec::new()));
                }
                let roles: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
                    "select r.id from {} r join {} t on t.id = r.template_id where t.code = $1 and r.campus_id = $2",
                    self.table("role"),
                    self.table("role_template")
                )))
                .bind(GUEST_TEMPLATE)
                .bind(campus.as_uuid())
                .fetch_all(conn)
                .await
                .map_err(kampus_db::classify)?;
                Ok(Some(
                    roles
                        .into_iter()
                        .map(|role| Held {
                            grant: None,
                            role: RoleId::from_uuid(role),
                            scope: campus,
                        })
                        .collect(),
                ))
            }
            Actor::ViewAs(principal, session) => {
                if kind == PermissionKind::Write || !self.principal_active(conn, principal).await? {
                    return Ok(None);
                }
                let row = sqlx::query(sql(format!(
                    "select scope_id, role_id from {} where id = $1 and principal_id = $2 and ended_at is null",
                    self.table("view_as_session")
                )))
                .bind(session.as_uuid())
                .bind(principal.as_uuid())
                .fetch_optional(conn)
                .await
                .map_err(kampus_db::classify)?;
                let Some(row) = row else { return Ok(None) };
                let scope: uuid::Uuid = row.get("scope_id");
                if !ids.contains(&scope) {
                    return Ok(None);
                }
                Ok(Some(vec![Held {
                    grant: None,
                    role: RoleId::from_uuid(row.get("role_id")),
                    scope: ScopeId::from_uuid(scope),
                }]))
            }
        }
    }

    /// Whether a principal exists and is active.
    async fn principal_active(&self, conn: &mut PgConnection, principal: crate::PrincipalId) -> Result<bool> {
        let active: Option<bool> = sqlx::query_scalar(sql(format!(
            "select active from {} where id = $1",
            self.table("principal")
        )))
        .bind(principal.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(active == Some(true))
    }

    /// The scopes, among those under the actor's grants, where a permission is allowed: what a list
    /// filters by in its query, before paging.
    ///
    /// # Errors
    ///
    /// An `unavailable` error when the database fails.
    pub async fn allowed_scopes(&self, actor: &Actor, permission: &str) -> Result<Vec<ScopeId>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let roots: Vec<uuid::Uuid> = match *actor {
            Actor::Principal(principal) => sqlx::query_scalar(sql(format!(
                "select distinct scope_id from {} where principal_id = $1 and valid_from <= $2 and (valid_until is null or valid_until > $2)",
                self.table("grant")
            )))
            .bind(principal.as_uuid())
            .bind(self.now().as_offset_date_time())
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?,
            Actor::Visitor(campus) => vec![campus.as_uuid()],
            Actor::ViewAs(..) => Vec::new(),
        };
        let candidates: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct descendant_id from {} where ancestor_id = any($1)",
            self.table("scope_closure")
        )))
        .bind(&roots)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut allowed = Vec::new();
        for candidate in candidates {
            let scope = ScopeId::from_uuid(candidate);
            if self
                .evaluate(&mut conn, actor, permission, scope, false)
                .await?
                .allowed
            {
                allowed.push(scope);
            }
        }
        allowed.sort();
        Ok(allowed)
    }

    /// Where an actor holds a permission within a scope and below it, among the scopes of the kinds a list reads, read
    /// on the caller's connection so that the list filters by it in its query before paging. `within` is checked, and
    /// so is every scope of those kinds below it where the answer may change:
    ///
    /// - a grant of the actor whose role allows or forbids the permission there, by its own value or by an override on
    ///   the scope of the grant or above it (never one whose role does neither, as the grants of a learner's
    ///   enrolments);
    /// - an override of the permission for a role the actor holds (the guest roles of a visitor, the role of "view
    ///   as"), which covers the overrides below a grant;
    /// - the scope of a "view as" session;
    /// - a campus, when `within` is a platform or a tenant;
    /// - for a write, a frozen category, where a write is refused, and so below it.
    ///
    /// Between two of them the answer stays the same along a chain of those kinds, which [`Granting::holds_along`]
    /// relies on; when none of those that could change the answer of `within` does, the others are not checked. The
    /// cost is one check per such scope, however large the tree. Only categories are named for being frozen: a frozen
    /// scope of another kind, as an archived course, is not, and a write there is refused only by its own check.
    ///
    /// # Errors
    ///
    /// A `not_found` error for an unknown scope, an `unavailable` error when the database fails.
    pub async fn granting_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        within: ScopeId,
        kinds: &[ScopeKind],
    ) -> Result<Granting> {
        let mut granting = Granting {
            within,
            allowed: BTreeSet::new(),
            denied: BTreeSet::new(),
        };
        let Some(declared) = self.declared(conn, permission).await? else {
            tracing::warn!(permission, "check of an undeclared or retired permission");
            return Ok(granting);
        };
        let path = self.path(conn, within).await?;
        let at_within = self
            .evaluate_along(conn, actor, permission, &declared, &path, false)
            .await?;
        if at_within.allowed {
            granting.allowed.insert(within);
        }
        if at_within.rule == "inactive_account" {
            return Ok(granting);
        }
        let reading = Reading {
            kinds,
            campuses: kinds.contains(&ScopeKind::Campus)
                && path
                    .first()
                    .is_some_and(|s| s.kind.rank() < ScopeKind::Campus.rank()),
            frozen: declared.kind == PermissionKind::Write && kinds.contains(&ScopeKind::Category),
        };
        let (first, rest): (Vec<_>, Vec<_>) = self
            .turns_in(conn, actor, permission, within, &reading)
            .await?
            .into_iter()
            .partition(|(_, turn)| {
                if at_within.allowed {
                    turn.may_refuse
                } else {
                    turn.may_allow
                }
            });
        self.place_in(conn, actor, permission, &declared, first, &mut granting)
            .await?;
        let turned = if at_within.allowed {
            !granting.denied.is_empty()
        } else {
            !granting.allowed.is_empty()
        };
        if turned {
            self.place_in(conn, actor, permission, &declared, rest, &mut granting)
                .await?;
        }
        Ok(granting)
    }

    /// Checks each scope and adds it to those where the permission is allowed or to those where it is refused.
    async fn place_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        declared: &Declared,
        scopes: Vec<(ScopeId, Turn)>,
        granting: &mut Granting,
    ) -> Result<()> {
        for (scope, _) in scopes {
            let path = self.path(conn, scope).await?;
            if self
                .evaluate_along(conn, actor, permission, declared, &path, false)
                .await?
                .allowed
            {
                granting.allowed.insert(scope);
            } else {
                granting.denied.insert(scope);
            }
        }
        Ok(())
    }

    /// The scopes of the kinds read below `within` where the answer of a check may change for an actor, in one query:
    /// the grants of a principal whose role allows or forbids the permission on the scope of the grant or above it,
    /// the overrides of the permission for a role the actor holds, the scope of a "view as" session, and, when the
    /// reading asks for them, the campuses and the frozen categories. Campuses and frozen categories are found through
    /// the index on the kind and the frozen state of a scope, never by walking the scopes below `within`.
    async fn turns_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        within: ScopeId,
        reading: &Reading<'_>,
    ) -> Result<BTreeMap<ScopeId, Turn>> {
        let (principal, session, visitor) = match *actor {
            Actor::Principal(principal) => (Some(principal.as_uuid()), None, None),
            Actor::ViewAs(principal, session) => (None, Some((session.as_uuid(), principal.as_uuid())), None),
            Actor::Visitor(campus) => (None, None, Some(campus.as_uuid())),
        };
        let (scope, closure) = (self.table("scope"), self.table("scope_closure"));
        let below = |kind: &str, frozen: &str, turn: &str| {
            format!(
                " union all
                 select s.id, {turn} from {scope} s
                 where s.kind = '{kind}'{frozen} and exists (select 1 from {closure} c
                     where c.ancestor_id = $1 and c.descendant_id = s.id and c.depth > 0)"
            )
        };
        let campuses = if reading.campuses {
            below("campus", "", "true, true")
        } else {
            String::new()
        };
        let frozen = if reading.frozen {
            below("category", " and s.frozen", "false, true")
        } else {
            String::new()
        };
        let kinds: Vec<&str> = reading.kinds.iter().map(|k| k.as_str()).collect();
        let rows = sqlx::query(sql(format!(
            "with roles as (
                 select g.role_id from {grant} g
                 where g.principal_id = $3 and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
                 union
                 select v.role_id from {view_as} v where v.id = $5 and v.principal_id = $6 and v.ended_at is null
                 union
                 select r.id from {role} r join {template} t on t.id = r.template_id where t.code = $8 and r.campus_id = $7
             )
             select t.scope_id, t.may_allow, t.may_refuse from (
                 select g.scope_id,
                     exists (select 1 from {own} p where p.role_id = g.role_id and p.permission_code = $2
                         and p.value = 'allow')
                         or exists (select 1 from {overrides} o join {closure} u on u.ancestor_id = o.scope_id
                             where u.descendant_id = g.scope_id and o.role_id = g.role_id and o.permission_code = $2
                             and o.value = 'allow') as may_allow,
                     exists (select 1 from {own} p where p.role_id = g.role_id and p.permission_code = $2
                         and p.value = 'forbid')
                         or exists (select 1 from {overrides} o join {closure} u on u.ancestor_id = o.scope_id
                             where u.descendant_id = g.scope_id and o.role_id = g.role_id and o.permission_code = $2
                             and o.value = 'forbid') as may_refuse
                 from {grant} g join {closure} c on c.descendant_id = g.scope_id
                 where c.ancestor_id = $1 and c.depth > 0 and g.principal_id = $3
                     and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
                 union all
                 select o.scope_id, o.value <> 'forbid', o.value <> 'allow'
                 from {overrides} o join {closure} c on c.descendant_id = o.scope_id
                 where c.ancestor_id = $1 and c.depth > 0 and o.permission_code = $2
                     and o.role_id in (select role_id from roles)
                 union all
                 select v.scope_id, true, true from {view_as} v join {closure} c on c.descendant_id = v.scope_id
                 where c.ancestor_id = $1 and c.depth > 0 and v.id = $5 and v.principal_id = $6 and v.ended_at is null
                 {campuses}{frozen}
             ) t (scope_id, may_allow, may_refuse)
             join {scope} s on s.id = t.scope_id
             where s.kind = any($9::text[])",
            grant = self.table("grant"),
            view_as = self.table("view_as_session"),
            role = self.table("role"),
            template = self.table("role_template"),
            own = self.table("role_permission"),
            overrides = self.table("permission_override"),
        )))
        .bind(within.as_uuid())
        .bind(permission)
        .bind(principal)
        .bind(self.now().as_offset_date_time())
        .bind(session.map(|(id, _)| id))
        .bind(session.map(|(_, principal)| principal))
        .bind(visitor)
        .bind(GUEST_TEMPLATE)
        .bind(&kinds)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut turns: BTreeMap<ScopeId, Turn> = BTreeMap::new();
        for row in rows {
            let turn = turns.entry(ScopeId::from_uuid(row.get("scope_id"))).or_default();
            turn.may_allow |= row.get::<bool, _>("may_allow");
            turn.may_refuse |= row.get::<bool, _>("may_refuse");
        }
        turns.retain(|_, turn| turn.may_allow || turn.may_refuse);
        Ok(turns)
    }
}
