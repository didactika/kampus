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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The service of the choice: the question as a person finds it, what they choose, and what whoever runs the course does
//! with it. It asks activities for the course module as the person sees it, so what hides, closes or moves the dates of an
//! activity holds here too.

mod answer;
pub(crate) mod life;
mod people;
mod personal;
mod read;
mod rules;
pub(crate) mod summary;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::Activities;
use kampus_activity::people::Roster;
use kampus_common::Result;
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_events::Events;
use kampus_module::ServiceContext;
use kampus_progress::Progress;
use kampus_users::Users;

use crate::module::NAME;
use crate::permissions::{ANSWER, ANSWERS_VIEW};

/// The most people whose answers are changed at once.
pub const MAX_TOGETHER: usize = 200;

/// The fewest people whose answers are told to learners without names: with fewer, who knows their own would know those
/// of the others.
pub const FEWEST: i64 = 3;

/// Who looks at the answers and who is expected to give one.
pub(crate) const ROSTER: Roster = Roster {
    review: ANSWERS_VIEW,
    take_part: ANSWER,
};

/// The choices of an installation.
#[derive(Debug, Clone)]
pub struct Choices {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the course modules.
    activities: Activities,
    /// Courses, which tells who takes part.
    courses: Courses,
    /// Events, to tell what people chose.
    events: Events,
    /// Progress, which counts an answer as something handed in.
    progress: Progress,
    /// Users, for the names people show.
    users: Users,
}

/// Adds the choices to the services of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let choices = Choices {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        courses: context.service()?,
        events: context.service()?,
        progress: context.service()?,
        users: context.service()?,
    };
    Ok(context.with(choices))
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

/// The person who acts as themselves: a visitor has no answer, and whoever sees the course as another role leaves none.
pub(crate) fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(person) => Some(*person),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

impl Choices {
    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        table(&self.db, name)
    }
}
