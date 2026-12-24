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
//! Whether someone holds more than another person: what an administrator may do to the way into an account must not give
//! them, through it, a power they do not hold.

use std::collections::BTreeMap;

use kampus_common::Result;
use sqlx::{PgConnection, Row};

use super::granting::CHUNK;
use crate::{Access, Actor, PrincipalId, ScopeId, sql};

impl Access {
    /// The first permission with a risk, by code, that a person holds in some scope where the actor does not; `None`
    /// when the actor holds everywhere every such permission of the person. The permissions without a risk, such as
    /// those of a learner in their courses, give no power over others and do not count. What an archived course keeps from
    /// them for now does, since they have it back when it opens again.
    ///
    /// Only where the grants of the person give a permission, by the role or by an override, is checked, with two
    /// queries for each permission however many scopes there are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn holds_more_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
        actor: &Actor,
    ) -> Result<Option<String>> {
        for (permission, scopes) in self.risky_places_in(conn, person).await? {
            let Some(declared) = self.declared(conn, actor, &permission).await? else {
                continue;
            };
            for scopes in scopes.chunks(CHUNK) {
                let lacking: Vec<ScopeId> = self
                    .allowed_in_each(conn, actor, &permission, &declared, scopes, true)
                    .await?
                    .into_iter()
                    .filter_map(|(scope, allowed)| (!allowed).then_some(scope))
                    .collect();
                if lacking.is_empty() {
                    continue;
                }
                let more = self
                    .allowed_in_each(
                        conn,
                        &Actor::Principal(person),
                        &permission,
                        &declared,
                        &lacking,
                        true,
                    )
                    .await?;
                if more.iter().any(|(_, allowed)| *allowed) {
                    return Ok(Some(permission));
                }
            }
        }
        Ok(None)
    }

    /// Where the grants of a person may give them each permission with a risk: the scope of a grant whose role allows
    /// it, by its own value or by an override there or above, and the scope of an override below that allows it.
    async fn risky_places_in(
        &self,
        conn: &mut PgConnection,
        person: PrincipalId,
    ) -> Result<BTreeMap<String, Vec<ScopeId>>> {
        let rows = sqlx::query(sql(format!(
            "with held as (
                 select distinct g.role_id, g.scope_id from {grant} g
                 where g.principal_id = $1 and g.valid_from <= $2 and (g.valid_until is null or g.valid_until > $2)
             )
             select distinct t.permission_code, t.scope_id from (
                 select v.permission_code, h.scope_id from held h
                 join {own} v on v.role_id = h.role_id and v.value = 'allow'
                 union all
                 select o.permission_code, h.scope_id from held h
                 join {closure} c on c.descendant_id = h.scope_id
                 join {overrides} o on o.scope_id = c.ancestor_id and o.role_id = h.role_id and o.value = 'allow'
                 union all
                 select o.permission_code, o.scope_id from held h
                 join {closure} c on c.ancestor_id = h.scope_id and c.depth > 0
                 join {overrides} o on o.scope_id = c.descendant_id and o.role_id = h.role_id and o.value = 'allow'
             ) t (permission_code, scope_id)
             join {permission} p on p.code = t.permission_code and p.retired_at is null and cardinality(p.risks) > 0
             order by t.permission_code, t.scope_id",
            grant = self.table("grant"),
            own = self.table("role_permission"),
            overrides = self.table("permission_override"),
            closure = self.table("scope_closure"),
            permission = self.table("permission"),
        )))
        .bind(person.as_uuid())
        .bind(self.now().as_offset_date_time())
        .fetch_all(conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut places: BTreeMap<String, Vec<ScopeId>> = BTreeMap::new();
        for row in &rows {
            places
                .entry(row.get("permission_code"))
                .or_default()
                .push(ScopeId::from_uuid(row.get("scope_id")));
        }
        Ok(places)
    }
}
