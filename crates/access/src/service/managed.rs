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

//! A campus that has someone able to grant roles in it is never left without anyone: a change of a grant, a role, an
//! override or an account that could do it looks at the campuses it reaches before and after, and is refused.

use kampus_common::{Error, Result};
use sqlx::PgConnection;

use crate::permissions::GRANT_CREATE;
use crate::{Access, Actor, PrincipalId, ScopeId, sql};

/// The campuses a change reaches that had someone able to manage access in them before it.
pub(crate) struct Managed(Vec<ScopeId>);

impl Access {
    /// The managed campuses that a change in some scopes reaches: those scopes and the campuses below them; a change
    /// below a campus reaches none. They stay locked until the transaction ends, so that of two changes made at the
    /// same time the second sees what the first left.
    pub(crate) async fn managed_from(&self, conn: &mut PgConnection, scopes: &[ScopeId]) -> Result<Managed> {
        let ids: Vec<uuid::Uuid> = scopes.iter().map(ScopeId::as_uuid).collect();
        let campuses: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select s.id from {} s where s.kind = 'campus' and exists (select 1 from {} c
                 where c.descendant_id = s.id and c.ancestor_id = any($1))
             order by s.id for no key update",
            self.table("scope"),
            self.table("scope_closure")
        )))
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut managed = Vec::with_capacity(campuses.len());
        for campus in campuses.into_iter().map(ScopeId::from_uuid) {
            if self.managed(conn, campus).await? {
                managed.push(campus);
            }
        }
        Ok(Managed(managed))
    }

    /// Refuses a change that left one of the campuses it reached without an active person able to grant roles in it.
    pub(crate) async fn ensure_still_managed(&self, conn: &mut PgConnection, before: &Managed) -> Result<()> {
        for campus in &before.0 {
            if !self.managed(conn, *campus).await? {
                return Err(
                    Error::conflict("access.campus_unmanaged").with_param("campus", campus.to_string())
                );
            }
        }
        Ok(())
    }

    /// Whether a campus has an active principal able to grant roles in it. Only the holders of a role that allows it
    /// are checked, never every member of the campus, and what the token of a request carries does not count.
    async fn managed(&self, conn: &mut PgConnection, campus: ScopeId) -> Result<bool> {
        let candidates: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct g.principal_id from {grant} g join {principal} p on p.id = g.principal_id and p.active
             where g.scope_id in (select ancestor_id from {closure} where descendant_id = $1)
                 and g.valid_from <= $2 and (g.valid_until is null or g.valid_until > $2)
                 and (exists (select 1 from {own} o where o.role_id = g.role_id and o.permission_code = $3
                         and o.value = 'allow')
                     or exists (select 1 from {overrides} o where o.role_id = g.role_id and o.permission_code = $3
                         and o.scope_id = $1 and o.value = 'allow'))",
            grant = self.table("grant"),
            principal = self.table("principal"),
            closure = self.table("scope_closure"),
            own = self.table("role_permission"),
            overrides = self.table("permission_override"),
        )))
        .bind(campus.as_uuid())
        .bind(self.now().as_offset_date_time())
        .bind(GRANT_CREATE)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        for candidate in candidates {
            let actor = Actor::Principal(PrincipalId::from_uuid(candidate));
            if self
                .evaluate_carried(conn, &actor, GRANT_CREATE, campus, (true, None))
                .await?
                .allowed
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
