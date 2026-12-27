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

//! The composition of modules: the server reads the descriptor of every module of the build
//! from the generated registry, in the order of the module table of the architecture. `kampus-db` adds
//! its own steps first.

use std::sync::{Arc, LazyLock};

use async_trait::async_trait;
use kampus_common::{ErrorKind, Result};
use kampus_db::{Database, ModuleSteps};
use kampus_module::Module;
use kampus_plugins::Declarer;

use crate::wiring::registry::MODULES;

/// The upgrade steps of every module of this build, in dependency order.
pub static SCHEMAS: LazyLock<Vec<ModuleSteps>> =
    LazyLock::new(|| MODULES.iter().map(|m| m.schema()).collect());

/// Brings what the modules of this build declare into the database at start-up: permissions and role
/// templates, with the values of every module for each template merged, event types and listeners, settings, and job
/// types and schedules. What the installed plugins declare goes with them, since each kind of declaration is one list of
/// everything the campus has; when it does not go in, the campus starts without it. It is told again while the plugins
/// change meanwhile, so the last one who tells always tells what there is.
///
/// # Errors
///
/// The errors of [`kampus_access::Access::sync`] and [`kampus_tasks::Tasks::sync_declarations`].
pub async fn sync_declarations(db: &Database) -> Result<()> {
    let mut modules = everything(db).await?;
    loop {
        match declare(db, &modules).await {
            Err(error) if error.kind() != ErrorKind::Unavailable && modules.len() > MODULES.len() => {
                tracing::error!(%error, "what the plugins declare was left out: the campus could not take it");
                return declare(db, MODULES).await;
            }
            done => done?,
        }
        let now = everything(db).await?;
        if now.len() == modules.len() && now.iter().zip(&modules).all(|(a, b)| std::ptr::eq(*a, *b)) {
            return Ok(());
        }
        modules = now;
    }
}

/// The modules of this build and the plugins installed on the campus.
async fn everything(db: &Database) -> Result<Vec<&'static Module>> {
    let mut modules = MODULES.to_vec();
    modules.extend(kampus_plugins::declared(db, MODULES).await?);
    Ok(modules)
}

/// Tells what the modules of a campus declare again when its plugins change.
#[derive(Debug, Clone)]
pub struct Declarations(pub Database);

#[async_trait]
impl Declarer for Declarations {
    async fn declare(&self) -> Result<()> {
        sync_declarations(&self.0).await
    }
}

/// Brings what some modules declare into the database: their permissions, events, settings, components, file areas,
/// types of activity, notifications and jobs.
///
/// # Errors
///
/// Those of the module that takes each thing.
pub async fn declare(db: &Database, modules: &[&Module]) -> Result<()> {
    use kampus_common::Clock;
    kampus_access::Access::new(db.clone(), Arc::new(kampus_common::SystemClock))
        .sync_modules(modules)
        .await?;
    kampus_events::Events::new(db.clone())
        .sync_declarations(modules)
        .await?;
    kampus_settings::Settings::new(
        db.clone(),
        kampus_access::Access::new(db.clone(), Arc::new(kampus_common::SystemClock)),
    )
    .sync_declarations(modules)
    .await?;
    kampus_customise::Customise::new(
        db.clone(),
        kampus_access::Access::new(db.clone(), Arc::new(kampus_common::SystemClock)),
    )
    .sync_declarations(modules)
    .await?;
    kampus_files::Files::new(
        db.clone(),
        kampus_access::Access::new(db.clone(), Arc::new(kampus_common::SystemClock)),
        None,
        [0; 32],
        String::new(),
    )
    .sync_declarations(modules)
    .await?;
    {
        let access = kampus_access::Access::new(db.clone(), Arc::new(kampus_common::SystemClock));
        let courses = kampus_courses::Courses::new(
            db.clone(),
            access.clone(),
            Arc::new(kampus_common::SystemClock),
            Arc::new(kampus_courses::CampusMembers),
        );
        let files = kampus_files::Files::new(db.clone(), access.clone(), None, [0; 32], String::new());
        kampus_activities::Activities::new(db.clone(), access, courses, files)
            .sync_declarations(modules)
            .await?;
    }
    kampus_notify::Notify::new(db.clone())
        .sync_declarations(modules)
        .await?;
    kampus_tasks::Tasks::new(db.clone())
        .sync_declarations(modules, kampus_common::SystemClock.now())
        .await
}

/// The oldest release still supported: columns may be dropped only when it no longer reads them.
pub const OLDEST_SUPPORTED: &str = kampus_common::PLATFORM.upgrade_from;
