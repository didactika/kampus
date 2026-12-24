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

//! Removing a plugin with everything it keeps. None of its code runs, so one that is broken is removed as any other.

use kampus_access::Acting;
use kampus_common::{Error, FieldError, Result};

use super::about;
use crate::events::REMOVED;
use crate::{Plugins, sql};

/// How long the tables of a plugin are waited for.
const WAIT: &str = "10s";

impl Plugins {
    /// Removes a plugin: its tables, its versions and its failures at once, and its files with the next cleaning. What
    /// the campus was told of its settings and permissions stays for the day it is installed again, and its name stays
    /// its own. One whose name a release of the campus took is removed the same way, and what the release brought stays.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `plugins.manage` or a recent sign-in, `not_found` for an unknown plugin or one built with the campus,
    /// `validation` (`plugins.remove_unconfirmed`) unless `confirm` is its name in the campus, and `conflict`
    /// (`plugins.not_granted`) for one that was never installed, which is turned down instead.
    pub async fn remove(&self, acting: &Acting, component: &str, confirm: &str) -> Result<()> {
        self.require_deciding(acting).await?;
        let mut tx = self.0.db.begin().await?;
        self.turn_in(&mut tx).await?;
        let (id, version, _) = self.standing_in(&mut tx, component).await?;
        if confirm != component {
            return Err(Error::validation(
                "plugins.remove_unconfirmed",
                vec![FieldError::new("confirm", "confirm")],
            ));
        }
        let tables_of_the_build = self
            .0
            .modules
            .built()
            .iter()
            .any(|m| m.name == component && !m.steps.is_empty());
        if !tables_of_the_build {
            sqlx::raw_sql(sql(format!(
                "set local lock_timeout = '{WAIT}'; drop schema if exists {} cascade",
                self.schema_of(component)
            )))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        for table in ["version", "migration", "failure", "file"] {
            sqlx::query(sql(format!(
                "delete from {} where plugin_id = $1",
                self.table(table)
            )))
            .bind(&id)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        sqlx::query(sql(format!(
            "update {} set state = 'removed', reason = null, revision = revision + 1, changed_at = now() where id = $1",
            self.table("plugin")
        )))
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.tell_in(
            &mut tx,
            REMOVED,
            Some(&acting.actor),
            about(&id, component, &version),
        )
        .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.settle().await
    }
}
