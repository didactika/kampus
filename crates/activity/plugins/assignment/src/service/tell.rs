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

//! Telling people what happens in an assignment. Everything is read again when somebody is told, so nobody hears of what
//! they may no longer open, nor of a grade that waits.

use std::collections::BTreeMap;

use kampus_access::{Actor, PrincipalId, ScopeId, ScopeKind};
use kampus_activities::{ModuleId, Opened, Target, Values};
use kampus_common::{Clock, Error, ErrorKind, Result, SystemClock, Timestamp};
use kampus_courses::CourseState;
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::ROSTER;
use crate::events;
use crate::module::NAME;
use crate::permissions::{GRADE, SUBMIT};
use crate::settings::notifications::{COMMENTED, DATES_GIVEN, DUE_SOON, HANDED_IN, RETURNED};
use crate::{Assignments, State};

/// How long before the due date those who have not handed in are told.
const SOON: time::Duration = time::Duration::hours(24);

/// Nothing, when what is told of is gone or may no longer be read.
fn there<T>(found: Result<T>) -> Result<Option<T>> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A date as part of what a notification is told once for.
fn part(date: Option<Timestamp>) -> String {
    date.map_or_else(String::new, |date| date.to_string())
}

impl Assignments {
    /// Publishes that something happened to the work of somebody, in the transaction of the change.
    pub(super) async fn publish_in(
        &self,
        conn: &mut PgConnection,
        code: &str,
        opened: &Opened,
        (account, by): (PrincipalId, PrincipalId),
    ) -> Result<()> {
        let id = opened.module.id;
        let payload = json!({ "module": id, "course": opened.course, "account": account });
        let mut event = Publish::new(code, Some(id.as_uuid()), payload);
        event.scope = Some(opened.module.scope.as_uuid());
        event.actor = Some(by.as_uuid());
        self.events.publish_in(conn, event).await.map(drop)
    }

    /// The campus of an assignment and what a notification says of it; none when its course is not open.
    async fn said_of(&self, opened: &Opened) -> Result<Option<(ScopeId, Value)>> {
        let Some(course) = there(self.courses.course(opened.course).await)? else {
            return Ok(None);
        };
        if course.state != CourseState::Published {
            return Ok(None);
        }
        let campus = self
            .access
            .path_of(course.scope)
            .await?
            .into_iter()
            .find(|above| above.kind == ScopeKind::Campus)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))?
            .id;
        let said = json!({
            "about": opened.module.title,
            "module": opened.module.id,
            "course": opened.course,
            "course_name": course.full_name,
        });
        Ok(Some((campus, said)))
    }

    /// Tells some people of an assignment something, once for each cause; returns how many it told.
    async fn tell(
        &self,
        code: &str,
        (opened, people): (&Opened, &[PrincipalId]),
        cause: &str,
    ) -> Result<u64> {
        if people.is_empty() {
            return Ok(0);
        }
        let Some((campus, said)) = self.said_of(opened).await? else {
            return Ok(0);
        };
        self.notify
            .notify_people(code, (campus, people), &said, cause)
            .await
    }

    /// Tells whoever grades somebody that their work arrived: those who teach in the course, and in separate groups only
    /// whoever has that person in theirs.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell_who_grades(
        &self,
        (id, account): (ModuleId, PrincipalId),
        cause: &str,
        services: &ServiceContext,
    ) -> Result<u64> {
        let Some(opened) = there(self.activities.of_itself(id, NAME).await)? else {
            return Ok(0);
        };
        let there_now = self.courses.participants_of(opened.course).await?;
        let grade = self
            .access
            .holding_among(&there_now, GRADE, opened.module.scope)
            .await?;
        let mut people = Vec::new();
        for person in grade.into_iter().filter(|person| *person != account) {
            let actor = Actor::Principal(person);
            let Some(theirs) = there(self.activities.opened(&actor, id, NAME, services).await)? else {
                continue;
            };
            if self.looks_at(&actor, GRADE, &theirs, account).await? {
                people.push(person);
            }
        }
        self.tell(HANDED_IN, (&opened, &people), cause).await
    }

    /// Tells the author of a piece of work that it was given back, or that something was said of it when they may read it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell_author(
        &self,
        event: &str,
        (id, account): (ModuleId, PrincipalId),
        cause: &str,
        services: &ServiceContext,
    ) -> Result<u64> {
        let actor = Actor::Principal(account);
        let Some(opened) = there(self.activities.opened(&actor, id, NAME, services).await)? else {
            return Ok(0);
        };
        let code = if event == events::RETURNED {
            RETURNED
        } else if self.sees_grade(&actor, &opened, account).await? {
            COMMENTED
        } else {
            return Ok(0);
        };
        self.tell(code, (&opened, &[account]), cause).await
    }

    /// Tells a person, or the people of a group, that their dates in an assignment are others: not when they were taken
    /// away, nor when they may hand in nothing else, which whoever closed it tells them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell_dates(&self, id: ModuleId, target: Target, services: &ServiceContext) -> Result<u64> {
        let Some(opened) = there(self.activities.of_itself(id, NAME).await)? else {
            return Ok(0);
        };
        let Some(exception) = self.activities.exception_of(id, target).await? else {
            return Ok(0);
        };
        let Values {
            due_at, cutoff_at, ..
        } = exception.values;
        let now = SystemClock.now();
        if (due_at.is_none() && cutoff_at.is_none()) || cutoff_at.is_some_and(|at| at <= now) {
            return Ok(0);
        }
        let people = match target {
            Target::Person(person) => vec![person],
            Target::Group(group) => self.courses.group_members_of(group).await?,
        };
        let hand_in = self
            .access
            .holding_among(&people, SUBMIT, opened.module.scope)
            .await?;
        let people: Vec<PrincipalId> = hand_in.into_iter().collect();
        let people = self.activities.open_to(&opened.module, &people, services).await?;
        let cause = format!("{id}:{}:{}", part(due_at), part(cutoff_at));
        self.tell(DATES_GIVEN, (&opened, &people), &cause).await
    }

    /// Tells those who have not handed in an assignment that is due within a day, by the dates of each, once for each due
    /// date; returns how many it told.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell_due_soon(&self, services: &ServiceContext) -> Result<u64> {
        let now = SystemClock.now();
        let soon = Timestamp::from_offset_date_time(now.as_offset_date_time() + SOON);
        let mut told = 0;
        for id in self.activities.due_within(NAME, (now, soon)).await? {
            let Some(opened) = there(self.activities.of_itself(id, NAME).await)? else {
                continue;
            };
            let did: Vec<_> = self
                .placed(id)
                .await?
                .into_iter()
                .filter(|placed| placed.state == State::Submitted)
                .map(|placed| placed.account)
                .collect();
            let missing = ROSTER.missing(&opened, &did, services).await?;
            let values = self
                .activities
                .effective_values_of_people(&opened.module, &missing)
                .await?;
            let mut due: BTreeMap<Timestamp, Vec<PrincipalId>> = BTreeMap::new();
            for (person, values) in values {
                if let Some(at) = values.due_at.filter(|at| (now..=soon).contains(at))
                    && values.cutoff_at.is_none_or(|cutoff| cutoff > now)
                {
                    due.entry(at).or_default().push(person);
                }
            }
            for (at, people) in due {
                let people = self.activities.open_to(&opened.module, &people, services).await?;
                told += self
                    .tell(DUE_SOON, (&opened, &people), &format!("{id}:{at}"))
                    .await?;
            }
        }
        Ok(told)
    }
}
