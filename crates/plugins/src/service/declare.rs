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

//! What installed plugins declare, told to the modules that keep declarations. They keep one list of everything the
//! campus has, so it is always told whole: the modules of the build and the plugins together.

use async_trait::async_trait;
use kampus_common::Result;
use kampus_db::Database;
use kampus_module::Module;
use kampus_plugin_host::Manifest;
use sqlx::Row;

use super::load::document;
use super::projection::projected;
use crate::{module, sql};

/// Brings what every module of the campus declares into the database again. Only whoever composes the modules knows all
/// of them, so the server gives this.
#[async_trait]
pub trait Declarer: Send + Sync {
    /// Tells every declaration.
    async fn declare(&self) -> Result<()>;
}

/// The plugins of an installation as modules, for its declarations: those that run, and those that do not without what
/// would work by itself. Nothing of a plugin is run nor compiled.
///
/// # Errors
///
/// `unavailable` when the database fails.
pub async fn declared(db: &Database, built: &[&Module]) -> Result<Vec<&'static Module>> {
    let schema = db.prefix().schema(module::NAME);
    let rows = sqlx::query(sql(format!(
        "select p.state, v.id, v.manifest from {schema}.\"plugin\" p
         join {schema}.\"version\" v on v.plugin_id = p.id and v.state = 'current'
         where p.state in ('enabled', 'disabled') order by p.component"
    )))
    .fetch_all(db.pool())
    .await
    .map_err(kampus_db::classify)?;
    let mut modules = Vec::new();
    for row in &rows {
        let manifest: Manifest = match document(row, "manifest") {
            Ok(manifest) => manifest,
            Err(error) => {
                tracing::error!(%error, "a plugin is left out: this release does not read its manifest");
                continue;
            }
        };
        let component = manifest.component();
        if built.iter().any(|m| m.name == component) {
            tracing::error!(
                plugin = component,
                "a plugin is left out: this release brings one with its name"
            );
            continue;
        }
        let projected = projected(row.get("id"), &manifest, built);
        modules.push(if row.get::<String, _>("state") == "enabled" {
            projected.enabled
        } else {
            projected.paused
        });
    }
    Ok(modules)
}
