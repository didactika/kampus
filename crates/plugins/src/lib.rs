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

//! Plugins of Kampus: the packages installed on a running campus. This module takes a package, checks who signed it,
//! shows what it asks for, makes its tables once an administrator grants it, and has it run in every process of the
//! server without starting any of them again. The engine that runs them is `kampus-plugin-host`; here is what the
//! campus answers them, as whoever they work for would be answered.

pub mod db;
pub mod events;
pub mod http;
pub mod jobs;
pub mod model;
pub mod module;
pub mod observers;
pub mod permissions;
pub mod privacy;
pub mod service;
pub mod settings;

pub use model::{
    Acted, Asked, Kind, Message, MessageTone, Names, NewVersion, PluginDetail, PluginInfo, Publisher,
    PublisherId, Reason, Recorded, Shown, State,
};
pub use module::MODULE;
pub use service::declare::{Declarer, declared};
pub use service::load::Loaded;
pub use service::view::{Address, At, Pressed, Reader};

use std::sync::{Arc, OnceLock};

use kampus_access::Access;
use kampus_customise::Customise;
use kampus_db::Database;
use kampus_events::Events;
use kampus_files::Files;
use kampus_module::Modules;
use kampus_plugin_host::outbound::Outbound;
use kampus_plugin_host::{Host, Platform};
use kampus_settings::Settings;

use service::campus::Campus;
use service::load::Shelf;

/// The plugins of an installation. Every copy sees the same ones.
#[derive(Clone)]
pub struct Plugins(Arc<Parts>);

/// What the service is made of.
pub(crate) struct Parts {
    /// The database of the installation.
    pub(crate) db: Database,
    /// Access, for who manages plugins.
    pub(crate) access: Access,
    /// Settings, for whether packages nobody signed are taken.
    pub(crate) settings: Settings,
    /// Events, to tell of each step.
    pub(crate) events: Events,
    /// Files, for the images plugins show.
    pub(crate) files: Files,
    /// The pages of the campus, for where each widget is.
    pub(crate) customise: Customise,
    /// The modules of the campus, which the plugins that run join.
    pub(crate) modules: Modules,
    /// Brings what modules declare into the database again; none in a test without a server.
    pub(crate) declarer: Option<Arc<dyn Declarer>>,
    /// The plugins of this process.
    pub(crate) shelf: Arc<Shelf>,
    /// What answers the plugins.
    pub(crate) campus: Arc<Campus>,
    /// The engine, made when the first plugin is loaded.
    pub(crate) host: OnceLock<Arc<Host>>,
    /// Keeps one turn of loading at a time.
    pub(crate) loading: tokio::sync::Mutex<()>,
}

impl std::fmt::Debug for Plugins {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plugins")
            .field("db", &self.0.db)
            .finish_non_exhaustive()
    }
}

impl Plugins {
    /// The same reaching the internet its own way, for tests that answer what plugins ask themselves.
    #[must_use]
    pub fn with_outbound(self, outbound: Outbound) -> Self {
        self.0.campus.reach_by(outbound);
        self
    }

    /// The campus as plugins see it, for whoever has a plugin work without this service.
    #[must_use]
    pub fn platform(&self) -> Arc<dyn Platform> {
        self.0.campus.clone()
    }

    /// The quoted name of a table of this module.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.0.db.prefix().schema(module::NAME))
    }
}

/// Wraps SQL built by this module as audited: only quoted, prefixed table names are interpolated, and
/// every value is bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
