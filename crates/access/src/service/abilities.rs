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

//! What an actor may do in a scope, all at once: every permission a check there would allow, read in two queries
//! however many permissions there are. Clients ask it to offer only what the person may do; each operation still
//! checks its own permission.

use kampus_common::{Error, Result};
use sqlx::Row;

use super::acting::carried_by_token;
use super::check::{Declared, Facts, decide, held};
use super::review::{PermissionInfo, permission_info};
use crate::permissions::GUEST_TEMPLATE;
use crate::{Access, Actor, RoleId, ScopeId, sql};

impl Access {
    /// The query of the values every permission has for the roles an actor holds on the path of a scope.
    fn values_sql(&self) -> String {
        format!(
            "with held as (
                 select g.id as grant_id, g.role_id, g.scope_id from {grant} g
                 where g.principal_id = $2 and g.scope_id = any($1) and g.valid_from <= $3
                     and (g.valid_until is null or g.valid_until > $3)
                 union all
                 select null, v.role_id, v.scope_id from {view_as} v
                 where v.id = $4 and v.principal_id = $5 and v.ended_at is null and v.expires_at > $3
                     and v.scope_id = any($1)
                 union all
                 select null, r.id, r.campus_id from {role} r join {template} t on t.id = r.template_id
                 where t.code = $7 and r.campus_id = $6 and r.campus_id = any($1)
             ),
             placed as (
                 select h.*, c.depth, t.code = $7 as guest from held h
                 join {closure} c on c.descendant_id = $8 and c.ancestor_id = h.scope_id
                 join {role} r on r.id = h.role_id join {template} t on t.id = r.template_id
             ),
             set as (
                 select distinct on (v.role_id, v.permission_code) v.role_id, v.permission_code, v.value, v.scope_id
                 from {overrides} v join {closure} c on c.descendant_id = $8 and c.ancestor_id = v.scope_id
                 join {scope} s on s.id = v.scope_id join {scope} here on here.id = $8
                 where v.role_id in (select role_id from held)
                     and (here.campus_id is null or s.campus_id is not null)
                 order by v.role_id, v.permission_code, v.value = 'forbid' desc, c.depth
             )
             select p.code, p.module, p.kind, p.risks, p.lowest_kind, cardinality(p.risks) > 0 as risky,
                 h.grant_id, h.role_id, h.scope_id, h.guest, own.value as own,
                 o.value as set_value, o.scope_id as set_at
             from {permission} p
             left join placed h on true
             left join {own} own on own.role_id = h.role_id and own.permission_code = p.code
             left join set o on o.role_id = h.role_id and o.permission_code = p.code
             where p.retired_at is null
             order by p.code, h.depth, h.grant_id",
            grant = self.table("grant"),
            view_as = self.table("view_as_session"),
            role = self.table("role"),
            template = self.table("role_template"),
            own = self.table("role_permission"),
            overrides = self.table("permission_override"),
            permission = self.table("permission"),
            scope = self.table("scope"),
            closure = self.table("scope_closure"),
        )
    }

    /// The permissions a check would allow an actor in a scope, by code.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown scope, `unavailable` when the database fails.
    pub async fn abilities(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<PermissionInfo>> {
        let (principal, session, visitor) = match *actor {
            Actor::Principal(principal) => (Some(principal.as_uuid()), None, None),
            Actor::ViewAs(principal, session) => (None, Some((session.as_uuid(), principal.as_uuid())), None),
            Actor::Visitor(campus) => (None, None, Some(campus.as_uuid())),
        };
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let place = sqlx::query(sql(format!(
            "select array_agg(c.ancestor_id) as path, coalesce(bool_or(a.frozen), false) as frozen,
                 ($2::uuid is null or exists (select 1 from {} where id = $2 and active)) as active
             from {} c join {} a on a.id = c.ancestor_id where c.descendant_id = $1",
            self.table("principal"),
            self.table("scope_closure"),
            self.table("scope")
        )))
        .bind(scope.as_uuid())
        .bind(principal.or(session.map(|(_, principal)| principal)))
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let path: Vec<uuid::Uuid> = place
            .get::<Option<Vec<uuid::Uuid>>, _>("path")
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?;
        let rows = sqlx::query(sql(self.values_sql()))
            .bind(&path)
            .bind(principal)
            .bind(self.now().as_offset_date_time())
            .bind(session.map(|(id, _)| id))
            .bind(session.map(|(_, principal)| principal))
            .bind(visitor)
            .bind(GUEST_TEMPLATE)
            .bind(scope.as_uuid())
            .fetch_all(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        let mut able = Vec::new();
        for of_one in rows.chunk_by(|a, b| a.get::<&str, _>("code") == b.get::<&str, _>("code")) {
            let Some(first) = of_one.first() else { continue };
            let info = permission_info(first)?;
            let carried = carried_by_token(actor, &info.code)
                .is_none_or(|scopes| scopes.iter().any(|s| path.contains(&s.as_uuid())));
            let mut roles = Vec::new();
            for row in of_one {
                if let Some(role) = row.get::<Option<uuid::Uuid>, _>("role_id") {
                    roles.push(held(row, RoleId::from_uuid(role))?);
                }
            }
            let declared = Declared {
                kind: info.kind,
                risky: first.get("risky"),
                active: place.get("active"),
            };
            let facts = Facts {
                frozen: place.get("frozen"),
                carried,
                held: roles,
            };
            if decide(actor, &info.code, &declared, &facts, false).allowed {
                able.push(info);
            }
        }
        Ok(able)
    }
}
