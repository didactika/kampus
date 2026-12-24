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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Installs a plugin that is not in the build in a whole campus, and takes it out again.

use kampus_access::Access;
use kampus_common::PLATFORM_VERSION;
use kampus_db::{ComponentRecord, Upgrader};
use kampus_events::Events;
use kampus_module::Module;
use kampus_notify::Notify;
use kampus_server::wiring::{components, registry::MODULES};
use kampus_settings::Settings;

use crate::support::site::site;

/// Installs a plugin with all it declares, and checks that nothing of it stays when it is taken out.
pub(crate) async fn installs(plugin: &'static Module) {
    let site = site().await.with_plugin(plugin).await;
    let modules: Vec<&Module> = MODULES.iter().copied().chain([plugin]).collect();
    let access: Access = site.context.service().unwrap();
    access.sync_modules(&modules).await.unwrap();
    Events::new(site.db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    Settings::new(site.db.clone(), access.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    Notify::new(site.db.clone())
        .sync_declarations(&modules)
        .await
        .unwrap();
    let mut with: Vec<_> = MODULES.iter().map(|m| m.schema()).collect();
    let without = with.clone();
    with.push(plugin.schema());
    let mut records = components::records();
    records.push(ComponentRecord {
        name: plugin.name.to_owned(),
        kind: "plugin",
        origin: "external",
        version: plugin.manifest.version.to_owned(),
        maturity: plugin.manifest.maturity.as_str(),
        schema: (!plugin.steps.is_empty()).then_some(plugin.name),
    });
    Upgrader::new(&site.db, &with, PLATFORM_VERSION)
        .with_components(records)
        .apply(true)
        .await
        .unwrap();
    let taken_out = Upgrader::new(&site.db, &without, PLATFORM_VERSION)
        .with_components(components::records())
        .uninstall(plugin.name)
        .await;
    assert!(taken_out.is_ok(), "it cannot be taken out: {taken_out:?}");
    let left: bool = sqlx::query_scalar("select to_regnamespace($1) is not null")
        .bind(site.db.prefix().schema(plugin.name))
        .fetch_one(site.db.pool())
        .await
        .unwrap();
    assert!(!left, "its tables are still there");
    access.sync_modules(MODULES).await.unwrap();
    site.drop().await;
}
