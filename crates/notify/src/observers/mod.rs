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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What notify does when other modules change things: a grade the person may see, a state a teacher decided, a course
//! they completed or the decision on their request to join one becomes a notification. All run after the change commits,
//! and what a person may see is decided by the module that owns it; what happens to the work of a learner is told only
//! to whoever takes part in the course as one. Each says what it is about by name (`about`, the
//! graded item or the activity, and `course_name`), so its text can be read without opening the campus.

use kampus_access::{Access, Actor, PrincipalId};
use kampus_activities::{Activities, ModuleId};
use kampus_common::{Error, ErrorKind};
use kampus_courses::{CourseId, Courses};
use kampus_enrol::{Enrol, RequestId};
use kampus_module::{EventRun, JobFuture, ListenerDeclaration};
use kampus_records::{RecordId, Records};
use serde_json::json;

use crate::Notify;

/// The listeners of this module.
pub const LISTENERS: &[ListenerDeclaration] = &[
    ListenerDeclaration {
        event: kampus_records::events::GRADE_CHANGED,
        name: "notify_grade_posted",
        run: notify_grade_posted,
    },
    ListenerDeclaration {
        event: kampus_progress::events::EXCEPTION_CHANGED,
        name: "notify_state_decided",
        run: notify_state_decided,
    },
    ListenerDeclaration {
        event: kampus_progress::events::COURSE_COMPLETED,
        name: "notify_course_completed",
        run: notify_course_completed,
    },
    ListenerDeclaration {
        event: kampus_enrol::events::REQUEST_DECIDED,
        name: "notify_request_decided",
        run: notify_request_decided,
    },
];

/// Tells a person that their request to join a course was approved or rejected, with the reason when there is one. The
/// reason is read where it is kept, so no event carries it.
fn notify_request_decided(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let account: PrincipalId = payload(&run, "account")?;
        let course: CourseId = payload(&run, "course")?;
        let request: RequestId = payload(&run, "request")?;
        let approved: bool = payload(&run, "approved")?;
        let Some(course_name) = course_name(&run, course).await? else {
            return Ok(());
        };
        let reason = match run.services.service::<Enrol>()?.request(request).await {
            Ok(request) => request.reason,
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        run.services
            .service::<Notify>()?
            .notify(
                if approved {
                    kampus_enrol::settings::notifications::REQUEST_APPROVED
                } else {
                    kampus_enrol::settings::notifications::REQUEST_REJECTED
                },
                account,
                json!({
                    "request": request,
                    "course": course,
                    "course_name": course_name,
                    "reason": reason,
                }),
                Some(&run.event.id.to_string()),
            )
            .await
            .map(drop)
    })
}

/// Tells a person they completed a course.
fn notify_course_completed(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let account: PrincipalId = payload(&run, "account")?;
        let course: CourseId = payload(&run, "course")?;
        if !course_notifies(&run).await? {
            return Ok(());
        }
        let Some(course_name) = course_name(&run, course).await? else {
            return Ok(());
        };
        run.services
            .service::<Notify>()?
            .notify(
                kampus_progress::settings::notifications::COURSE_COMPLETED,
                account,
                json!({ "course": course, "course_name": course_name }),
                Some(&run.event.id.to_string()),
            )
            .await
            .map(drop)
    })
}

/// Whether the course of a progress event tells its people about their progress (`progress.notify`).
async fn course_notifies(run: &EventRun<'_>) -> Result<bool, Error> {
    let Some(scope) = run.event.scope else {
        return Ok(true);
    };
    run.services
        .service::<kampus_progress::Progress>()?
        .notifies(kampus_access::ScopeId::from_uuid(scope))
        .await
}

/// The name of a course; none when it is gone, and then there is nothing to tell.
async fn course_name(run: &EventRun<'_>, course: CourseId) -> Result<Option<String>, Error> {
    match run.services.service::<Courses>()?.course(course).await {
        Ok(course) => Ok(Some(course.full_name)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The person and the course of an event, and what else its payload names.
fn payload<T: serde::de::DeserializeOwned>(run: &EventRun<'_>, field: &str) -> Result<T, Error> {
    serde_json::from_value(run.event.payload[field].clone())
        .map_err(|_| Error::validation("notify.event_invalid", vec![]))
}

/// Whether a person takes part in a course as a learner now. Whoever teaches or administers it may have a grade or a
/// state of their own, such as one given to try an activity, and whoever left keeps theirs: neither is news to them.
async fn learns(run: &EventRun<'_>, course: CourseId, account: PrincipalId) -> Result<bool, Error> {
    let courses = run.services.service::<Courses>()?;
    if !courses.takes_part(course, account).await? {
        return Ok(false);
    }
    let scope = match courses.course(course).await {
        Ok(course) => course.scope,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let learners = run
        .services
        .service::<Access>()?
        .holding_among(&[account], kampus_progress::permissions::TRACKED, scope)
        .await?;
    Ok(learners.contains(&account))
}

/// Tells a learner of the course about a new grade when they may see it: a grade that is hidden, or was taken away, is
/// not announced.
fn notify_grade_posted(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let record: RecordId = payload(&run, "record")?;
        let course: CourseId = payload(&run, "course")?;
        let account: PrincipalId = payload(&run, "account")?;
        if !learns(&run, course, account).await? {
            return Ok(());
        }
        let records = run.services.service::<Records>()?;
        let person = Actor::Principal(account);
        let shown = records
            .grades_for(&person, course, account)
            .await
            .is_ok_and(|grades| {
                grades
                    .iter()
                    .any(|g| g.record == record && (g.final_value.is_some() || g.text.is_some()))
            });
        if !shown {
            return Ok(());
        }
        let Some(course_name) = course_name(&run, course).await? else {
            return Ok(());
        };
        let item = match records.record(&person, record).await {
            Ok(item) => item,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        run.services
            .service::<Notify>()?
            .notify(
                kampus_records::settings::notifications::GRADE_POSTED,
                account,
                json!({
                    "record": record,
                    "about": item.title,
                    "module": item.course_module,
                    "course": course,
                    "course_name": course_name,
                }),
                Some(&run.event.id.to_string()),
            )
            .await
            .map(drop)
    })
}

/// Tells a learner of the course that a teacher decided their state on a course module.
fn notify_state_decided(run: EventRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let account: PrincipalId = payload(&run, "account")?;
        let course: CourseId = payload(&run, "course")?;
        let module: ModuleId = payload(&run, "module")?;
        if !course_notifies(&run).await? || !learns(&run, course, account).await? {
            return Ok(());
        }
        let Some(course_name) = course_name(&run, course).await? else {
            return Ok(());
        };
        let activities = run.services.service::<Activities>()?;
        let about = match activities.module(&Actor::Principal(account), module).await {
            Ok(module) => module.title,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        run.services
            .service::<Notify>()?
            .notify(
                kampus_progress::settings::notifications::STATE_DECIDED,
                account,
                json!({
                    "module": module,
                    "about": about,
                    "course": course,
                    "course_name": course_name,
                    "state": run.event.payload["state"],
                }),
                Some(&run.event.id.to_string()),
            )
            .await
            .map(drop)
    })
}
