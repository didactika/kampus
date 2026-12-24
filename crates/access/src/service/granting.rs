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

//! Where a permission holds, for lists: the scopes within another where the answer of a check changes, and every scope
//! under the grants of an actor where it is allowed. Scopes are checked together, never one at a time.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::{Error, Result};
use sqlx::{PgConnection, Row};

use super::acting::carried_by_token;
use super::check::Declared;
use crate::model::PermissionKind;
use crate::permissions::GUEST_TEMPLATE;
use crate::{Access, Actor, ScopeId, ScopeKind, sql};

/// How many scopes one query checks, so that the size of a campus never sets the size of a statement.
pub(super) const CHUNK: usize = 5_000;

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

impl Access {
    /// The scopes, among those under the actor's grants, where a permission is allowed. For someone who holds a role
    /// over a whole campus that is every scope of it: a list that reads rows of its own filters them with
    /// [`Access::granting_in`] instead.
    ///
    /// # Errors
    ///
    /// An `unavailable` error when the database fails.
    pub async fn allowed_scopes(&self, actor: &Actor, permission: &str) -> Result<Vec<ScopeId>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let Some(declared) = self.declared(&mut conn, actor, permission).await? else {
            return Ok(Vec::new());
        };
        if !declared.active {
            return Ok(Vec::new());
        }
        let (principal, session, visitor) = match *actor {
            Actor::Principal(principal) => (Some(principal.as_uuid()), None, None),
            Actor::ViewAs(_, session) => (None, Some(session.as_uuid()), None),
            Actor::Visitor(campus) => (None, None, Some(campus.as_uuid())),
        };
        let below: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct descendant_id from {} where ancestor_id in (
                 select scope_id from {}
                 where principal_id = $1 and valid_from <= $2 and (valid_until is null or valid_until > $2)
                 union select scope_id from {} where id = $3 and ended_at is null and expires_at > $2
                 union select $4::uuid where $4 is not null)",
            self.table("scope_closure"),
            self.table("grant"),
            self.table("view_as_session"),
        )))
        .bind(principal)
        .bind(self.now().as_offset_date_time())
        .bind(session)
        .bind(visitor)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let below: Vec<ScopeId> = below.into_iter().map(ScopeId::from_uuid).collect();
        let mut allowed = Vec::new();
        for scopes in below.chunks(CHUNK) {
            allowed.extend(
                self.allowed_in_each(&mut conn, actor, permission, &declared, scopes, false)
                    .await?
                    .into_iter()
                    .filter_map(|(scope, allowed)| allowed.then_some(scope)),
            );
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
    /// - for a write, a frozen category, where a write is refused, and so below it;
    /// - the scopes where the API token of the request carries the permission.
    ///
    /// Between two of them the answer stays the same along a chain of those kinds, which [`Granting::holds_along`]
    /// relies on; when none of those that could change the answer of `within` does, the others are not checked. They are
    /// checked together, however large the tree. Only categories are named for being frozen: a frozen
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
        let Some(declared) = self.declared(conn, actor, permission).await? else {
            return Ok(granting);
        };
        let allowed_within = self
            .allowed_in_each(conn, actor, permission, &declared, &[within], false)
            .await?
            .first()
            .map(|(_, allowed)| *allowed)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?;
        if allowed_within {
            granting.allowed.insert(within);
        }
        if !declared.active {
            return Ok(granting);
        }
        let above_campuses = kinds.contains(&ScopeKind::Campus)
            && self
                .kinds_in(conn, &[within])
                .await?
                .iter()
                .any(|(_, kind)| kind.rank() < ScopeKind::Campus.rank());
        let reading = Reading {
            kinds,
            campuses: above_campuses,
            frozen: declared.kind == PermissionKind::Write && kinds.contains(&ScopeKind::Category),
        };
        let (first, rest): (Vec<_>, Vec<_>) = self
            .turns_in(conn, actor, permission, within, &reading)
            .await?
            .into_iter()
            .partition(|(_, turn)| {
                if allowed_within {
                    turn.may_refuse
                } else {
                    turn.may_allow
                }
            });
        self.place_in(conn, actor, permission, &declared, first, &mut granting)
            .await?;
        let turned = if allowed_within {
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

    /// Checks scopes together and adds each to those where the permission is allowed or to those where it is refused.
    async fn place_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        declared: &Declared,
        scopes: Vec<(ScopeId, Turn)>,
        granting: &mut Granting,
    ) -> Result<()> {
        let scopes: Vec<ScopeId> = scopes.into_iter().map(|(scope, _)| scope).collect();
        for scopes in scopes.chunks(CHUNK) {
            for (scope, allowed) in self
                .allowed_in_each(conn, actor, permission, declared, scopes, false)
                .await?
            {
                if allowed {
                    granting.allowed.insert(scope);
                } else {
                    granting.denied.insert(scope);
                }
            }
        }
        Ok(())
    }

    /// The scopes of the kinds read below `within` where the answer of a check may change for an actor, in one query:
    /// the grants of a principal whose role allows or forbids the permission on the scope of the grant or above it,
    /// the overrides of the permission for a role the actor holds, the scope of a "view as" session, the scopes where
    /// the token of the request carries the permission, and, when the reading asks for them, the campuses and the
    /// frozen categories. Campuses and frozen categories are found through the index on the kind and the frozen state
    /// of a scope, never by walking the scopes below `within`.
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
        let carried: Vec<uuid::Uuid> = carried_by_token(actor, permission)
            .unwrap_or_default()
            .iter()
            .map(ScopeId::as_uuid)
            .collect();
        let kinds: Vec<&str> = reading.kinds.iter().map(|k| k.as_str()).collect();
        let rows = sqlx::query(sql(format!(
            "with roles as (
                 select g.role_id from {grant} g
                 where g.principal_id = $3 and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
                 union
                 select v.role_id from {view_as} v where v.id = $5 and v.principal_id = $6 and v.ended_at is null
                     and v.expires_at > $4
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
                     and v.expires_at > $4
                 union all
                 select c.descendant_id, true, false from {closure} c
                 where c.ancestor_id = $1 and c.depth > 0 and c.descendant_id = any($10)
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
        .bind(&carried)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(joined(&rows))
    }
}

/// What each scope read may turn, with the rows of one scope joined.
fn joined(rows: &[sqlx::postgres::PgRow]) -> BTreeMap<ScopeId, Turn> {
    let mut turns: BTreeMap<ScopeId, Turn> = BTreeMap::new();
    for row in rows {
        let turn = turns.entry(ScopeId::from_uuid(row.get("scope_id"))).or_default();
        turn.may_allow |= row.get::<bool, _>("may_allow");
        turn.may_refuse |= row.get::<bool, _>("may_refuse");
    }
    turns.retain(|_, turn| turn.may_allow || turn.may_refuse);
    turns
}
