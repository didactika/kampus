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

//! One permission checked in many places or for many people at once, in a fixed number of queries: what a page that
//! shows dozens of courses, or a list of thousands of participants, asks instead of a check for each. The answers are
//! those [`Access::check`] gives one by one.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::Result;
use sqlx::{PgConnection, Row};

use super::check::{Facts, decide, held};
use super::granting::CHUNK;
use super::scope::PathScope;
use crate::permissions::GUEST_TEMPLATE;
use crate::{Access, Actor, PrincipalId, RoleId, ScopeId, sql};

impl Access {
    /// The scopes from each of some scopes up to the root, nearest first; an unknown scope is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn paths_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[ScopeId],
    ) -> Result<BTreeMap<ScopeId, Vec<PathScope>>> {
        let ids: Vec<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select c.descendant_id, s.id, s.kind, s.frozen, c.depth from {} c join {} s on s.id = c.ancestor_id
             where c.descendant_id = any($1) order by c.descendant_id, c.depth",
            self.table("scope_closure"),
            self.table("scope")
        )))
        .bind(&ids)
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut paths: BTreeMap<ScopeId, Vec<PathScope>> = BTreeMap::new();
        for row in &rows {
            paths
                .entry(ScopeId::from_uuid(row.get("descendant_id")))
                .or_default()
                .push(PathScope {
                    id: ScopeId::from_uuid(row.get("id")),
                    kind: row.get::<String, _>("kind").parse()?,
                    frozen: row.get("frozen"),
                    depth: row.get("depth"),
                });
        }
        Ok(paths)
    }

    /// The scopes, among those given, where an actor holds a permission; an unknown scope is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn allowed_among(
        &self,
        actor: &Actor,
        permission: &str,
        scopes: &[ScopeId],
    ) -> Result<BTreeSet<ScopeId>> {
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.allowed_among_in(&mut conn, actor, permission, scopes).await
    }

    /// As [`Access::allowed_among`], on a connection the caller holds, such as the transaction of a change.
    ///
    /// # Errors
    ///
    /// As [`Access::allowed_among`].
    pub async fn allowed_among_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scopes: &[ScopeId],
    ) -> Result<BTreeSet<ScopeId>> {
        self.allowed_each_in(conn, actor, permission, scopes, false).await
    }

    /// The scopes, among those given, where an actor holds a permission, checked as if none were frozen: for reading
    /// what only who changes a scope sees, as [`Access::require_while_frozen`] for one.
    ///
    /// # Errors
    ///
    /// As [`Access::allowed_among`].
    pub async fn allowed_among_while_frozen(
        &self,
        actor: &Actor,
        permission: &str,
        scopes: &[ScopeId],
    ) -> Result<BTreeSet<ScopeId>> {
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.allowed_each_in(&mut conn, actor, permission, scopes, true)
            .await
    }

    /// The scopes, among those given, where an actor holds a permission, as if none were frozen when asked.
    async fn allowed_each_in(
        &self,
        conn: &mut PgConnection,
        actor: &Actor,
        permission: &str,
        scopes: &[ScopeId],
        ignore_frozen: bool,
    ) -> Result<BTreeSet<ScopeId>> {
        if scopes.is_empty() {
            return Ok(BTreeSet::new());
        }
        let Some(declared) = self.declared(&mut *conn, actor, permission).await? else {
            return Ok(BTreeSet::new());
        };
        let mut found = BTreeSet::new();
        for scopes in scopes.chunks(CHUNK) {
            found.extend(
                self.allowed_in_each(&mut *conn, actor, permission, &declared, scopes, ignore_frozen)
                    .await?
                    .into_iter()
                    .filter_map(|(scope, allowed)| allowed.then_some(scope)),
            );
        }
        Ok(found)
    }

    /// The people, among those given, who hold a permission in a scope, whatever the API token of the request
    /// carries: it is asked about them, not on their behalf.
    ///
    /// Those with the same roles have the same answer, and in a course nearly everybody has the same ones, so it is decided
    /// once for each set of roles that say something of the permission.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn holding_among(
        &self,
        people: &[PrincipalId],
        permission: &str,
        scope: ScopeId,
    ) -> Result<BTreeSet<PrincipalId>> {
        if people.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let Some(declared) = self
            .declared(&mut conn, &Actor::Visitor(scope), permission)
            .await?
        else {
            return Ok(BTreeSet::new());
        };
        let ids: Vec<uuid::Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "with path as materialized (
                 select c.ancestor_id as id, c.depth, s.campus_id, s.frozen
                 from {closure} c join {scope} s on s.id = c.ancestor_id where c.descendant_id = $1
             ),
             told as materialized (
                 select p.role_id from {own} p where p.permission_code = $2
                 union
                 select v.role_id from path join {overrides} v on v.scope_id = path.id and v.permission_code = $2
             ),
             held as materialized (
                 select g.principal_id, g.role_id from {grant} g
                 where g.principal_id = any($3) and g.scope_id in (select id from path)
                     and g.role_id in (select role_id from told)
                     and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)
             ),
             away as materialized (select id from {principal} where id = any($3) and not active),
             alike as materialized (
                 select row_number() over () as id, roles, array_agg(principal_id) as people from (
                     select principal_id, array_agg(distinct role_id) as roles from held
                     where principal_id not in (select id from away) group by principal_id
                 ) one group by roles
             ),
             role_value as materialized (
                 select r.id as role_id, t.code = $5 as guest,
                     (select p.value from {own} p where p.role_id = r.id and p.permission_code = $2) as own,
                     o.value as set_value, o.scope_id as set_at
                 from {role} r join {template} t on t.id = r.template_id
                 left join lateral (
                     select v.value, v.scope_id from path
                     join {overrides} v on v.scope_id = path.id and v.role_id = r.id and v.permission_code = $2
                     where path.campus_id is not null
                         or not exists (select 1 from path below where below.campus_id is not null)
                     order by v.value = 'forbid' desc, path.depth limit 1
                 ) o on true
                 where r.id in (select unnest(roles) from alike)
             )
             select a.id, case when v.role_id = a.roles[1] then a.people end as people, null::uuid as grant_id,
                 v.role_id, $1 as scope_id, v.guest, v.own, v.set_value, v.set_at,
                 exists (select 1 from path where frozen) as frozen
             from alike a join role_value v on v.role_id = any(a.roles)",
            closure = self.table("scope_closure"),
            scope = self.table("scope"),
            grant = self.table("grant"),
            principal = self.table("principal"),
            own = self.table("role_permission"),
            role = self.table("role"),
            template = self.table("role_template"),
            overrides = self.table("permission_override"),
        )))
        .bind(scope.as_uuid())
        .bind(permission)
        .bind(&ids)
        .bind(self.now().as_offset_date_time())
        .bind(GUEST_TEMPLATE)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut alike: BTreeMap<i64, (Vec<uuid::Uuid>, Facts)> = BTreeMap::new();
        for row in &rows {
            let (people, facts) = alike.entry(row.get("id")).or_insert_with(|| {
                let facts = Facts {
                    frozen: row.get("frozen"),
                    carried: true,
                    held: Vec::new(),
                };
                (Vec::new(), facts)
            });
            people.extend(
                row.get::<Option<Vec<uuid::Uuid>>, _>("people")
                    .unwrap_or_default(),
            );
            facts.held.push(held(row, RoleId::from_uuid(row.get("role_id")))?);
        }
        let mut holding = BTreeSet::new();
        for (people, facts) in alike.into_values() {
            let people = people.into_iter().map(PrincipalId::from_uuid);
            let mut people = people.peekable();
            let Some(one) = people.peek().copied() else {
                continue;
            };
            if decide(&Actor::Principal(one), permission, &declared, &facts, false).allowed {
                holding.extend(people);
            }
        }
        Ok(holding)
    }
}
