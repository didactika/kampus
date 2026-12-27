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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The service of the forum: its discussions and their messages, for whoever may read and write them. It asks activities
//! for the course module as the person sees it, so what hides, closes or moves the dates of an activity holds here too,
//! and what is written in a discussion is written one after another.

mod files;
mod follow;
mod here;
pub(crate) mod life;
mod list;
mod manage;
mod messages;
mod personal;
mod reading;
pub mod rules;
mod search;
mod summarise;
pub(crate) mod summary;
mod tell;
mod versions;
mod write;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::Activities;
use kampus_common::{Error, ErrorKind, Result};
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_events::Events;
use kampus_files::Files;
use kampus_module::ServiceContext;
use kampus_notify::Notify;
use kampus_progress::Progress;
use kampus_settings::Settings;
use kampus_tasks::Tasks;
use kampus_users::Users;
use uuid::Uuid;

use crate::module::NAME;

pub use list::Listing;
pub use messages::{At, Turn};
pub use reading::Through;
pub use write::{Answering, Changing, Starting};

/// The most characters of a message, with its format.
pub const MAX_BODY: usize = 100_000;

/// The most characters of a title.
pub const MAX_TITLE: usize = 255;

/// How many unread messages are counted at most.
pub(crate) const MOST_UNREAD: i64 = 100;

/// The forums of an installation.
#[derive(Debug, Clone)]
pub struct Forums {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the course modules.
    activities: Activities,
    /// Courses, which tells who is in each group.
    courses: Courses,
    /// The events of what happens.
    events: Events,
    /// Files, which keeps those of the messages.
    files: Files,
    /// Notifications, which tell those who follow.
    notify: Notify,
    /// Progress, which counts who took part.
    progress: Progress,
    /// Settings, which has what a course hands down to its forums.
    settings: Settings,
    /// Jobs, which tell people once the change is made.
    tasks: Tasks,
    /// Users, for the names people show.
    users: Users,
}

/// An id for each row that is about to be written.
fn ids_of<T>(rows: &[T]) -> Vec<Uuid> {
    rows.iter().map(|_| Uuid::now_v7()).collect()
}

/// Adds the forums to the services of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let forums = Forums {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        courses: context.service()?,
        events: context.service()?,
        files: context.service()?,
        notify: context.service()?,
        progress: context.service()?,
        settings: context.service()?,
        tasks: context.service()?,
        users: context.service()?,
    };
    Ok(context.with(forums))
}

/// Wraps SQL built by this plugin as audited: only quoted, prefixed table names and its own conditions are interpolated,
/// and every value is bound.
pub(crate) fn sql(text: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(text)
}

/// The quoted name of a table of this plugin.
pub(crate) fn table(db: &Database, name: &str) -> String {
    format!("{}.\"{name}\"", db.prefix().schema(NAME))
}

/// The person who acts as themselves: a visitor writes nothing, and whoever sees the course as another role leaves none.
const fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(person) => Some(*person),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

/// The person who changes something, who does it as themselves.
fn author(actor: &Actor) -> Result<PrincipalId> {
    person(actor).ok_or_else(denied)
}

/// Refuses without saying more.
fn denied() -> Error {
    Error::permission_denied("access.denied")
}

/// A discussion that is not there, or that the actor does not read.
fn no_discussion() -> Error {
    Error::not_found("activity_forum.discussion_not_found")
}

/// A message that is not there, or that the actor does not read.
fn no_message() -> Error {
    Error::not_found("activity_forum.message_not_found")
}

/// A change made on something that changed meanwhile.
fn changed() -> Error {
    Error::new(ErrorKind::PreconditionFailed, "activity_forum.changed")
}

impl Forums {
    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        table(&self.db, name)
    }
}
