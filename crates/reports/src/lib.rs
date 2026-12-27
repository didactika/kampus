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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reports of Kampus: every module offers its own, declared with what it may be narrowed by and its columns, and here
//! they are listed for whoever may read them, read a page at a time with the rights of whoever asks at that moment, put
//! in a file that is theirs for a week or sent each week or month, and the people they tell of written to.

pub mod db;
pub mod http;
pub mod jobs;
pub mod model;
pub mod module;
pub mod permissions;
pub mod privacy;
pub mod service;
pub mod settings;

use std::sync::Arc;

use kampus_access::Access;
use kampus_activities::Activities;
use kampus_common::{Clock, Result, SystemClock};
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_module::strings::Strings;
use kampus_module::{Modules, ServiceContext};
use kampus_settings::Settings;
use kampus_users::Users;

pub use model::{Every, Export, ExportId, ExportState, Offered, Reader, Report, Schedule, ScheduleId};
pub use module::MODULE;
pub(crate) use service::export::EXPORT_LIFETIME;

/// The reports of an installation.
#[derive(Clone)]
pub struct Reports {
    /// The database of the installation.
    db: Database,
    /// Access, for who reads each report.
    access: Access,
    /// Courses, for the places reports are read in.
    courses: Courses,
    /// Activities, for whom each may look at in a course.
    activities: Activities,
    /// Users, for the language of whoever asks for a file.
    users: Users,
    /// Settings, for the time zone and the language of a campus.
    settings: Settings,
    /// The clock, for when a report is sent.
    clock: Arc<dyn Clock>,
    /// The modules of the campus, which declare the reports.
    modules: Modules,
    /// The texts of the reports, for their files.
    strings: Arc<Strings>,
}

impl std::fmt::Debug for Reports {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reports")
            .field("db", &self.db)
            .finish_non_exhaustive()
    }
}

impl Reports {
    /// The reports of a build, from the services of the modules before this one.
    ///
    /// # Errors
    ///
    /// `internal` (`module.service_missing`) without one of them.
    pub fn new(services: &ServiceContext) -> Result<Self> {
        let modules: Modules = services.service()?;
        Ok(Self {
            db: services.service()?,
            access: services.service()?,
            courses: services.service()?,
            activities: services.service()?,
            users: services.service()?,
            settings: services.service()?,
            strings: Arc::new(Strings::of(modules.built())),
            clock: Arc::new(SystemClock),
            modules,
        })
    }

    /// The reports with another clock.
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// The quoted name of a table of this module.
    fn table(&self, name: &str) -> String {
        format!("{}.\"{name}\"", self.db.prefix().schema(module::NAME))
    }
}

/// Adds the service of this module to those of the build.
fn services(context: ServiceContext) -> Result<ServiceContext> {
    let reports = Reports::new(&context)?;
    Ok(context.with(reports))
}

/// Wraps SQL built by this module as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}
