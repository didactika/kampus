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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The service of the survey: its questions as they are prepared and found, what people answer, and what whoever runs the
//! course reads and does with it. It asks activities for the course module as the person sees it, so what hides, closes
//! or moves the dates of an activity holds here too.

pub(crate) mod life;
mod people;
mod personal;
mod questions;
mod read;
mod remind;
mod respond;
mod responses;
mod results;
mod rules;
mod sheet;
pub(crate) mod summary;
mod templates;
mod waiting;

pub use responses::Picked;
pub use sheet::Sheet;

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::{Activities, ModuleId, Opened};
use kampus_activity::people::Roster;
use kampus_common::{Error, Result};
use kampus_courses::Courses;
use kampus_db::Database;
use kampus_events::Events;
use kampus_module::ServiceContext;
use kampus_notify::Notify;
use kampus_progress::Progress;
use kampus_tasks::Tasks;
use kampus_users::Users;
use sqlx::{PgConnection, Row};

use crate::module::NAME;
use crate::permissions::{ANSWER, RESPONSES_VIEW};

/// The fewest people whose responses are told to learners, and to anybody when they have no name: with fewer, who knows
/// their own would know those of the others. Those without a name also come in by so many.
pub const FEWEST: i64 = 3;

/// Who reads what was answered and who is expected to answer.
pub(crate) const ROSTER: Roster = Roster {
    review: RESPONSES_VIEW,
    take_part: ANSWER,
};

/// The surveys of an installation.
#[derive(Debug, Clone)]
pub struct Surveys {
    /// The database of the installation.
    db: Database,
    /// Access, for checks.
    access: Access,
    /// Activities, which has the course modules and the files of their texts.
    activities: Activities,
    /// Courses, which tells the name of a course.
    courses: Courses,
    /// Events, to tell that somebody answered.
    events: Events,
    /// Notifications, for reminders.
    notify: Notify,
    /// Progress, which counts a response as something handed in.
    progress: Progress,
    /// The background work, for reminders.
    tasks: Tasks,
    /// Users, for the names people show.
    users: Users,
}

/// The row of a survey.
#[derive(Debug, Clone, Copy)]
struct Kept {
    /// Whether it is anonymous.
    anonymous: bool,
    /// The version of its questions.
    version: i32,
    /// When those who did not answer were last reminded.
    reminded_at: Option<time::OffsetDateTime>,
}

/// Adds the surveys to the services of the process.
///
/// # Errors
///
/// `internal` (`module.service_missing`) when a service it needs is not there.
pub fn register(context: ServiceContext) -> Result<ServiceContext> {
    let surveys = Surveys {
        db: context.service()?,
        access: context.service()?,
        activities: context.service()?,
        courses: context.service()?,
        events: context.service()?,
        notify: context.service()?,
        progress: context.service()?,
        tasks: context.service()?,
        users: context.service()?,
    };
    Ok(context.with(surveys))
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

/// The person who acts as themselves: a visitor answers nothing, and whoever sees the course as another role leaves
/// nothing.
pub(crate) fn person(actor: &Actor) -> Option<PrincipalId> {
    match actor {
        Actor::Principal(person) => Some(*person),
        Actor::Visitor(_) | Actor::ViewAs(..) => None,
    }
}

/// The error of somebody who may not do something.
fn denied() -> Error {
    Error::permission_denied("access.denied")
}

/// How the row of a survey is held while something of it changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// It is only read.
    Not,
    /// Others may hold it so too, and nobody changes it: what a response is checked against stays while it is kept.
    Shared,
    /// Nobody else holds it: its questions change.
    Alone,
}

impl Surveys {
    /// The quoted name of a table of this plugin.
    fn table(&self, name: &str) -> String {
        table(&self.db, name)
    }

    /// The row of a survey.
    async fn kept_in(&self, conn: &mut PgConnection, id: ModuleId, held: Held) -> Result<Kept> {
        let lock = match held {
            Held::Not => "",
            Held::Shared => " for share",
            Held::Alone => " for update",
        };
        let row = sqlx::query(sql(format!(
            "select anonymous, version, reminded_at from {} where course_module_id = $1{lock}",
            self.table("survey")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(|| Error::not_found("activities.module_not_found"))?;
        Ok(Kept {
            anonymous: row.get("anonymous"),
            version: row.get("version"),
            reminded_at: row.get("reminded_at"),
        })
    }

    /// Whether somebody answered a survey.
    async fn answered_in(&self, conn: &mut PgConnection, id: ModuleId) -> Result<bool> {
        sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where course_module_id = $1)",
            self.table("response")
        )))
        .bind(id.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// Whose responses an actor reads in a survey with names, and everybody's in an anonymous one, where no response is of
    /// a person and so of a group.
    async fn reviewed(
        &self,
        actor: &Actor,
        permission: &str,
        opened: &Opened,
        (anonymous, group): (bool, Option<kampus_courses::GroupId>),
    ) -> Result<Option<Vec<uuid::Uuid>>> {
        if anonymous {
            self.access
                .require(actor, permission, opened.module.scope)
                .await?;
            return Ok(None);
        }
        self.activities
            .reviewed(actor, permission, (opened.course, &opened.module), group)
            .await
    }
}
