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

//! Readings for audiences on the caller's connection: whether a principal holds a role now in a scope or below it,
//! who holds one there, the scopes of a kind under a scope, and whether scopes and principals lie under another.

use std::collections::BTreeSet;

use kampus_common::Result;
use sqlx::{PgConnection, Row};

use crate::permissions::GUEST_TEMPLATE;
use crate::{Access, Actor, PrincipalId, RoleId, ScopeId, ScopeKind, sql};

impl Access {
    /// The scopes a person takes part in now: those where they hold a grant, and every scope above each, with
    /// their kinds. None for a visitor, nor for someone who views as another.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn taking_part(&self, actor: &Actor) -> Result<Vec<(ScopeId, ScopeKind)>> {
        let Actor::Principal(principal) = *actor else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(sql(format!(
            "select distinct s.id, s.kind from {} g
             join {} c on c.descendant_id = g.scope_id
             join {} s on s.id = c.ancestor_id
             where g.principal_id = $1 and g.valid_from <= $2 and (g.valid_until is null or g.valid_until > $2)
             order by s.id",
            self.table("grant"),
            self.table("scope_closure"),
            self.table("scope")
        )))
        .bind(principal.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        rows.iter()
            .map(|r| {
                Ok((
                    ScopeId::from_uuid(r.get("id")),
                    r.get::<String, _>("kind").parse()?,
                ))
            })
            .collect()
    }

    /// For each pair of a role (any role when none) and a scope, whether a principal holds it now through a grant in
    /// that scope or in a scope below it; in one query, in the order of the pairs.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn reaches_in(
        &self,
        conn: &mut PgConnection,
        principal: PrincipalId,
        pairs: &[(Option<RoleId>, ScopeId)],
    ) -> Result<Vec<bool>> {
        if pairs.is_empty() {
            return Ok(Vec::new());
        }
        let roles: Vec<Option<uuid::Uuid>> = pairs.iter().map(|(r, _)| r.map(|r| r.as_uuid())).collect();
        let scopes: Vec<uuid::Uuid> = pairs.iter().map(|(_, s)| s.as_uuid()).collect();
        let rows = sqlx::query(sql(format!(
            "select q.n, exists (select 1 from {grant} g join {closure} c on c.descendant_id = g.scope_id
                 where c.ancestor_id = q.scope and g.principal_id = $1 and (q.role is null or g.role_id = q.role)
                     and g.valid_from <= $4 and (g.valid_until is null or g.valid_until > $4)) as reached
             from unnest($2::uuid[], $3::uuid[]) with ordinality as q(role, scope, n) order by q.n",
            grant = self.table("grant"),
            closure = self.table("scope_closure")
        )))
        .bind(principal.as_uuid())
        .bind(&roles)
        .bind(&scopes)
        .bind(self.now().as_offset_date_time())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(|r| r.get::<bool, _>("reached")).collect())
    }

    /// The principals that hold a role now (any role when none) through a grant in a scope or below it, in order of
    /// id after `after`, at most `limit` of them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn holders_in(
        &self,
        conn: &mut PgConnection,
        role: Option<RoleId>,
        within: ScopeId,
        after: Option<PrincipalId>,
        limit: u32,
    ) -> Result<Vec<PrincipalId>> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct g.principal_id from {grant} g join {closure} c on c.descendant_id = g.scope_id
             where c.ancestor_id = $1 and ($2::uuid is null or g.role_id = $2)
                 and g.valid_from <= $3 and (g.valid_until is null or g.valid_until > $3)
                 and ($4::uuid is null or g.principal_id > $4)
             order by g.principal_id limit $5",
            grant = self.table("grant"),
            closure = self.table("scope_closure")
        )))
        .bind(within.as_uuid())
        .bind(role.map(|r| r.as_uuid()))
        .bind(self.now().as_offset_date_time())
        .bind(after.map(|a| a.as_uuid()))
        .bind(i64::from(limit))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The principals that hold some role now through a grant in one of some scopes, and not below them, in order of id:
    /// whoever runs a campus, for its campus and the platform.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn granted_at(&self, scopes: &[ScopeId]) -> Result<Vec<PrincipalId>> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct principal_id from {} where scope_id = any($1)
             and valid_from <= $2 and (valid_until is null or valid_until > $2) order by principal_id",
            self.table("grant")
        )))
        .bind(scopes.iter().map(ScopeId::as_uuid).collect::<Vec<_>>())
        .bind(self.now().as_offset_date_time())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(PrincipalId::from_uuid).collect())
    }

    /// The scopes of a kind in a scope or below it, the scope itself included, in order of id after `after`, at most
    /// `limit` of them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn descendants_in(
        &self,
        conn: &mut PgConnection,
        scope: ScopeId,
        kind: ScopeKind,
        after: Option<ScopeId>,
        limit: u32,
    ) -> Result<Vec<ScopeId>> {
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select s.id from {closure} c join {scope} s on s.id = c.descendant_id
             where c.ancestor_id = $1 and s.kind = $2 and ($3::uuid is null or s.id > $3)
             order by s.id limit $4",
            closure = self.table("scope_closure"),
            scope = self.table("scope")
        )))
        .bind(scope.as_uuid())
        .bind(kind.as_str())
        .bind(after.map(|a| a.as_uuid()))
        .bind(i64::from(limit))
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(ScopeId::from_uuid).collect())
    }

    /// Whether every one of some scopes is a scope or lies below it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn within_in(
        &self,
        conn: &mut PgConnection,
        ancestor: ScopeId,
        scopes: &[ScopeId],
    ) -> Result<bool> {
        let wanted: BTreeSet<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        if wanted.is_empty() {
            return Ok(true);
        }
        let ids: Vec<uuid::Uuid> = wanted.iter().copied().collect();
        let found: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where ancestor_id = $1 and descendant_id = any($2)",
            self.table("scope_closure")
        )))
        .bind(ancestor.as_uuid())
        .bind(&ids)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(usize::try_from(found).unwrap_or(0) == wanted.len())
    }

    /// Whether every one of some principals belongs to a campus that is a scope or lies below it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn principals_within_in(
        &self,
        conn: &mut PgConnection,
        ancestor: ScopeId,
        principals: &[PrincipalId],
    ) -> Result<bool> {
        let wanted: BTreeSet<uuid::Uuid> = principals.iter().map(PrincipalId::as_uuid).collect();
        if wanted.is_empty() {
            return Ok(true);
        }
        let ids: Vec<uuid::Uuid> = wanted.iter().copied().collect();
        let found: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {principal} p join {closure} c on c.descendant_id = p.campus_id
             where c.ancestor_id = $1 and p.id = any($2)",
            principal = self.table("principal"),
            closure = self.table("scope_closure")
        )))
        .bind(ancestor.as_uuid())
        .bind(&ids)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(usize::try_from(found).unwrap_or(0) == wanted.len())
    }

    /// The kinds of some scopes; a scope that does not exist is left out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn kinds_in(
        &self,
        conn: &mut PgConnection,
        scopes: &[ScopeId],
    ) -> Result<Vec<(ScopeId, ScopeKind)>> {
        let ids: Vec<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        let rows = sqlx::query(sql(format!(
            "select id, kind from {} where id = any($1)",
            self.table("scope")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        rows.iter()
            .map(|r| {
                Ok((
                    ScopeId::from_uuid(r.get("id")),
                    r.get::<String, _>("kind").parse()?,
                ))
            })
            .collect()
    }

    /// Among some roles, those that hold without a grant, such as the roles of visitors made from the guest template;
    /// and those that do not exist.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn implicit_roles_in(&self, conn: &mut PgConnection, roles: &[RoleId]) -> Result<Vec<RoleId>> {
        let ids: Vec<uuid::Uuid> = roles.iter().map(RoleId::as_uuid).collect();
        let explicit: BTreeSet<uuid::Uuid> = sqlx::query_scalar::<_, uuid::Uuid>(sql(format!(
            "select r.id from {} r join {} t on t.id = r.template_id where t.code <> $1 and r.id = any($2)",
            self.table("role"),
            self.table("role_template")
        )))
        .bind(GUEST_TEMPLATE)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .collect();
        Ok(roles
            .iter()
            .copied()
            .filter(|r| !explicit.contains(&r.as_uuid()))
            .collect())
    }
}
