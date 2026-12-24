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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The services a module registers itself: built from those of the process, and found by its routes and jobs.

use std::sync::Arc;

use kampus_access::Access;
use kampus_cache::Cache;
use kampus_common::{Clock, Result, Timestamp};
use kampus_db::Database;
use kampus_module::{Module, ServiceContext};
use kampus_server::wiring::services::register;

use crate::site::site;

/// The service of a plugin with tables, which needs everything a process has.
#[derive(Clone)]
struct Notes {
    /// The database of the installation.
    db: Database,
    /// Where "now" comes from.
    clock: Arc<dyn Clock>,
    /// The cache of the process.
    cache: Arc<dyn Cache>,
}

impl Notes {
    /// The instant of the clock.
    fn now(&self) -> Timestamp {
        self.clock.now()
    }
}

/// Registers the notes.
fn notes(context: ServiceContext) -> Result<ServiceContext> {
    context.service::<Access>()?;
    let notes = Notes {
        db: context.service()?,
        clock: context.service()?,
        cache: context.service()?,
    };
    Ok(context.with(notes))
}

/// Registers something that needs the notes, which nobody registered.
fn readers(context: ServiceContext) -> Result<ServiceContext> {
    let notes = context.service::<Notes>()?;
    Ok(context.with(notes))
}

/// A plugin that keeps notes.
const NOTES: Module = Module {
    name: "widget_notes",
    services: Some(notes),
    ..Module::EMPTY
};

/// A plugin that needs them.
const READERS: Module = Module {
    name: "widget_readers",
    services: Some(readers),
    ..Module::EMPTY
};

#[tokio::test]
async fn a_module_builds_its_service_from_the_database_the_clock_and_the_cache_of_the_process() {
    let site = site().await;
    let context = register(&[&NOTES, &READERS], site.context.clone()).unwrap();
    let notes = context.service::<Notes>().unwrap();
    assert_eq!(notes.db.prefix(), site.db.prefix());
    assert!(notes.now().as_offset_date_time().year() >= 2026);
    notes.cache.check().await.unwrap();
    site.drop().await;
}

#[tokio::test]
async fn a_module_whose_services_cannot_be_built_stops_the_process_naming_it() {
    let site = site().await;
    let error = register(&[&READERS], site.context.clone()).unwrap_err();
    assert_eq!(error.code(), "module.service_missing");
    assert!(
        error
            .params()
            .contains(&("module".to_owned(), "widget_readers".to_owned()))
    );
    site.drop().await;
}
