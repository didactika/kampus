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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The service of the assignment: the work of a person, what whoever teaches says of it, and where everybody stands. It
//! asks activities for the course module as the person sees it, so what hides, closes or moves the dates of an activity
//! holds here too, and every change of a piece of work goes one after another.

mod archive;
mod dates;
mod files;
mod grade;
pub(crate) mod life;
mod personal;
mod review;
pub mod rules;
mod sheet;
mod store;
pub(crate) mod summary;
mod tell;
mod work;

use std::collections::HashSet;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::Activities;
use kampus_activity::people::Roster;
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_events::Events;
use kampus_files::{FileId, Files};
use kampus_module::ServiceContext;
use kampus_notify::Notify;
use kampus_progress::Progress;
use kampus_records::Records;
use kampus_settings::Settings;
use kampus_users::Users;

use crate::module::NAME;
use crate::permissions::{SUBMISSIONS_VIEW, SUBMIT};

pub use dates::NewDates;
pub use grade::{Grading, Quick};
pub use review::Listing;
pub use sheet::{Decimals, Sheet};
pub use work::Saved;

/// The most characters of a text, with its format.
pub const MAX_TEXT: usize = 500_000;

/// The most characters of what is said with a grade, with its format.
pub const MAX_FEEDBACK: usize = 100_000;

/// The most characters of what is said when work is given back.
pub const MAX_NOTE: usize = 2_000;

/// The most people graded at once.
pub const MAX_AT_ONCE: usize = 100;

/// The most files given back with a grade.
pub const MAX_FEEDBACK_FILES: usize = 20;

/// Who looks at the work and who is expected to hand in.
pub(crate) const ROSTER: Roster = Roster {
    review: SUBMISSIONS_VIEW,
    take_part: SUBMIT,
};

/// The assignments of an installation.
#[derive(Debug, Clone)]
pub struct Assignments {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the course modules.
    activities: Activities,
    /// Courses, which tells who takes part.
    courses: Courses,
    /// Events, which tells what happens to the work.
    events: Events,
    /// Files, which keeps what is handed in.
    files: Files,
    /// Notifications, for whoever grades and whoever hands in.
    notify: Notify,
    /// Progress, which counts what is handed in.
    progress: Progress,
    /// Records, which keeps the grades.
    records: Records,
    /// Settings, for the text people accept.
    settings: Settings,
    /// Users, for the names people show.
    users: Users,
}

/// Adds the assignments to the services of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let assignments = Assignments {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        courses: context.service()?,
        events: context.service()?,
        files: context.service()?,
        notify: context.service()?,
        progress: context.service()?,
        records: context.service()?,
        settings: context.service()?,
        users: context.service()?,
    };
    Ok(context.with(assignments))
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed table names are interpolated, and every value is
/// bound.
pub(crate) fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// The quoted name of a table of this plugin.
pub(crate) fn table(db: &Database, name: &str) -> String {
    format!("{}.\"{name}\"", db.prefix().schema(NAME))
}

/// The person who acts as themselves: a visitor has no work, and whoever sees the course as another role leaves none.
const fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(person) => Some(*person),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

/// The person who changes something, who does it as themselves.
fn author(actor: &Actor) -> Result<PrincipalId> {
    person(actor).ok_or_else(|| Error::permission_denied("access.denied"))
}

/// Refuses a file that is asked for twice.
fn once_each(files: &[FileId]) -> Result<()> {
    let mut seen = HashSet::new();
    if files.iter().all(|file| seen.insert(file)) {
        return Ok(());
    }
    Err(Error::validation(
        "activity_assignment.file_repeated",
        vec![FieldError::new("files", "unique")],
    ))
}

/// A change made on something that changed meanwhile.
fn changed() -> Error {
    Error::new(ErrorKind::PreconditionFailed, "activity_assignment.changed")
}

impl Assignments {
    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        table(&self.db, name)
    }
}
