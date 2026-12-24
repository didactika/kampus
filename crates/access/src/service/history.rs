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

//! The history of grants, overrides and roles: who changed what, when, and the value before; and the events that tell
//! it to the other modules and to the audit log.

use kampus_common::Result;
use serde_json::Value as Json;
use sqlx::PgConnection;

use crate::{Access, PrincipalId, ScopeId, sql};

/// A change of access as its event tells it.
pub(crate) struct Told<'a> {
    /// The code of the event.
    pub(crate) code: &'a str,
    /// The scope it happened in.
    pub(crate) scope: ScopeId,
    /// Who made it.
    pub(crate) actor: Option<PrincipalId>,
    /// The grant, role, session or scope that changed.
    pub(crate) object: uuid::Uuid,
    /// What happened, with every field the event declares.
    pub(crate) payload: Json,
}

impl Access {
    /// Records one change in the transaction of the change itself.
    pub(crate) async fn record(
        &self,
        conn: &mut PgConnection,
        actor: Option<PrincipalId>,
        entity: &str,
        key: &str,
        before: Option<Json>,
        after: Option<Json>,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "insert into {} (id, actor, entity, entity_key, before, after, at) values ($1, $2, $3, $4, $5, $6, $7)",
            self.table("change")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(actor.map(|a| a.as_uuid()))
        .bind(entity)
        .bind(key)
        .bind(before)
        .bind(after)
        .bind(self.now().as_offset_date_time())
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Tells a change to the other modules in the transaction of the change itself.
    pub(crate) async fn tell(&self, conn: &mut PgConnection, told: Told<'_>) -> Result<()> {
        let campus = self.campus_of(&mut *conn, told.scope).await?;
        let mut event = kampus_events::Publish::new(told.code, Some(told.object), told.payload);
        event.scope = Some(told.scope.as_uuid());
        event.campus = campus.map(|c| c.as_uuid());
        event.actor = told.actor.map(|a| a.as_uuid());
        kampus_events::Events::new(self.db.clone())
            .publish_in(conn, event)
            .await
            .map(drop)
    }

    /// Tells the same change of many objects of a scope, made by a module, in a number of queries that does not grow
    /// with how many there are.
    pub(crate) async fn tell_many(
        &self,
        conn: &mut PgConnection,
        code: &str,
        scope: ScopeId,
        changes: Vec<(uuid::Uuid, Json)>,
    ) -> Result<()> {
        let campus = self.campus_of(&mut *conn, scope).await?.map(|c| c.as_uuid());
        let events = changes
            .into_iter()
            .map(|(object, payload)| {
                let mut event = kampus_events::Publish::new(code, Some(object), payload);
                event.scope = Some(scope.as_uuid());
                event.campus = campus;
                event
            })
            .collect();
        kampus_events::Events::new(self.db.clone())
            .publish_many_in(conn, events)
            .await
            .map(drop)
    }
}
