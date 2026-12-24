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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Enabling and disabling a plugin, and turning down the version that waits.

use kampus_access::Actor;
use kampus_common::{Error, Result};
use serde_json::json;
use sqlx::{PgConnection, Row};

use super::{about, not_found, with};
use crate::events::{DISABLED, ENABLED};
use crate::{PluginDetail, Plugins, Reason, State, sql};

impl Plugins {
    /// Has a plugin run again. Doing it with one that runs brings what it declares to the campus again, and lets it
    /// prepare what it could not when it was installed.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `not_found` for an unknown plugin, `conflict`
    /// (`plugins.name_taken`) for one built with the campus and (`plugins.not_granted`) for one that waits to be granted
    /// what it asks for.
    pub async fn enable(&self, actor: &Actor, component: &str) -> Result<PluginDetail> {
        self.require_manager(actor).await?;
        self.require_own_name(component)?;
        self.turn_to(actor, component, None).await?;
        self.greet(component).await?;
        self.plugin(actor, component).await
    }

    /// Stops a plugin. Its data, its settings and what it was granted stay.
    ///
    /// # Errors
    ///
    /// As [`Plugins::enable`].
    pub async fn disable(&self, actor: &Actor, component: &str) -> Result<PluginDetail> {
        self.turn_to(actor, component, Some(Reason::Administrator))
            .await?;
        self.plugin(actor, component).await
    }

    /// Puts a plugin in a state: disabled for a reason, or enabled without one.
    async fn turn_to(&self, actor: &Actor, component: &str, reason: Option<Reason>) -> Result<()> {
        self.require_manager(actor).await?;
        let mut tx = self.0.db.begin().await?;
        self.turn_in(&mut tx).await?;
        let (id, version, state) = self.standing_in(&mut tx, component).await?;
        let (wanted, code) = match reason {
            Some(_) => (State::Disabled, DISABLED),
            None => (State::Enabled, ENABLED),
        };
        if state != wanted {
            sqlx::query(sql(format!(
                "update {} set state = $2, reason = $3, revision = revision + 1, changed_at = now() where id = $1",
                self.table("plugin")
            )))
            .bind(&id)
            .bind(if reason.is_some() { "disabled" } else { "enabled" })
            .bind(reason.map(Reason::as_str))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            let told = about(&id, component, &version);
            let told = match reason {
                Some(reason) => with(told, json!({ "reason": reason.as_str() })),
                None => told,
            };
            self.tell_in(&mut tx, code, Some(actor), told).await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        self.settle().await
    }

    /// The identifier, the version and the state of a plugin that was installed.
    pub(super) async fn standing_in(
        &self,
        conn: &mut PgConnection,
        component: &str,
    ) -> Result<(String, String, State)> {
        let row = sqlx::query(sql(format!(
            "select p.id, p.state, v.version from {} p
             left join {} v on v.plugin_id = p.id and v.state = 'current' where p.component = $1 for update of p",
            self.table("plugin"),
            self.table("version")
        )))
        .bind(component)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(not_found)?;
        let state = State::read(row.get("state")).ok_or_else(not_found)?;
        let version: Option<String> = row.get("version");
        match version {
            Some(version) => Ok((row.get("id"), version, state)),
            None => Err(Error::conflict("plugins.not_granted")),
        }
    }

    /// Turns down the version of a plugin that waits. One that never ran is forgotten; the name of one that was
    /// installed before stays its own.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage`, `not_found` when nothing waits.
    pub async fn discard(&self, actor: &Actor, component: &str) -> Result<()> {
        self.require_manager(actor).await?;
        let mut tx = self.0.db.begin().await?;
        self.turn_in(&mut tx).await?;
        let id: String = sqlx::query_scalar(sql(format!(
            "select id from {} where component = $1 for update",
            self.table("plugin")
        )))
        .bind(component)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(not_found)?;
        if !self.discard_in(&mut tx, &id).await? {
            return Err(not_found());
        }
        sqlx::query(sql(format!(
            "delete from {} where id = $1 and state = 'waiting' and installed_at is null",
            self.table("plugin")
        )))
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "update {} set state = 'removed', changed_at = now() where id = $1 and state = 'waiting'",
            self.table("plugin")
        )))
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }
}
