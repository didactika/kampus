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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reports of the visits to a course, for whoever may look at them: who opened what, the latest first, and who has
//! not come in for some days. An activity the reader does not see is in neither.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Cursor, Error, Result, Timestamp};
use kampus_courses::CourseId;
use kampus_module::{ReportAsk, ReportCell, ReportFuture, ReportPage};
use kampus_users::Users;
use sqlx::Row;
use uuid::Uuid;

use crate::{Activities, ModuleId, sql};

/// How many people a search of a name finds at most.
const NAMED: u32 = 20_000;

/// Reads the report of who opened what in a course.
pub(crate) fn visits(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { ask.services.service::<Activities>()?.visits_report(ask).await })
}

/// Reads the report of who has not come into a course.
pub(crate) fn absent(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { ask.services.service::<Activities>()?.absent_report(ask).await })
}

/// The course a report of courses is read in.
fn course_of(ask: &ReportAsk<'_>) -> Result<CourseId> {
    ask.course
        .map(CourseId::from_uuid)
        .ok_or_else(|| Error::internal("reports.course_missing"))
}

impl Activities {
    /// Who opened what in a course, a line for each person, place and day, the latest first.
    async fn visits_report(&self, ask: ReportAsk<'_>) -> Result<ReportPage> {
        let course = course_of(&ask)?;
        let actor = Actor::reading(Some(ask.reader), ask.viewing)
            .ok_or_else(|| Error::permission_denied("access.denied"))?;
        let titles: HashMap<ModuleId, String> = self
            .course_modules(&actor, course)
            .await?
            .into_iter()
            .map(|module| (module.id, module.title))
            .collect();
        let users = ask.services.service::<Users>()?;
        let people = self.found(&ask, &users).await?;
        let after = ask.page.after().map(Cursor::instant).transpose()?;
        let limit = usize::try_from(ask.page.limit()).unwrap_or(usize::MAX);
        // The bound of the page is the earlier of the last day and the cursor, since the index is entered by it.
        let mut rows = sqlx::query(sql(format!(
            "select id, account_id, course_module_id, first_at, last_at, times from {}
             where course_id = $1 and (course_module_id is null or course_module_id = any($2))
               and ($3::uuid[] is null or account_id = any($3))
               and ($4::uuid is null or course_module_id = $4)
               and last_at >= coalesce($5::date::timestamp at time zone $7, '-infinity')
               and last_at < coalesce(($6::date + 1)::timestamp at time zone $7, 'infinity')
               and (last_at, id) < (least($8::timestamptz, coalesce(($6::date + 1)::timestamp at time zone $7, 'infinity')),
                   coalesce($9::uuid, $1))
             order by last_at desc, id desc limit $10",
            self.table("visit")
        )))
        .bind(course.as_uuid())
        .bind(titles.keys().map(ModuleId::as_uuid).collect::<Vec<_>>())
        .bind(&people)
        .bind(ask.choices.activity)
        .bind(ask.choices.from.map(kampus_common::Day::as_date))
        .bind(ask.choices.to.map(kampus_common::Day::as_date))
        .bind(ask.time_zone)
        .bind(after.map(|(at, _)| at.as_offset_date_time()))
        .bind(after.map(|(_, id)| id))
        .bind(i64::from(ask.page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let at = |row: &sqlx::postgres::PgRow, column: &str| {
            Timestamp::from_offset_date_time(row.get::<time::OffsetDateTime, _>(column))
        };
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = rows
            .last()
            .filter(|_| more)
            .map(|row| Cursor::at_instant(at(row, "last_at"), row.get("id")));
        let accounts: Vec<PrincipalId> = rows
            .iter()
            .map(|row| PrincipalId::from_uuid(row.get("account_id")))
            .collect();
        let names = users.names(&accounts).await?;
        let rows = rows
            .iter()
            .zip(&accounts)
            .map(|(row, account)| {
                let opened = row
                    .get::<Option<Uuid>, _>("course_module_id")
                    .map(ModuleId::from_uuid);
                let place = match opened.and_then(|id| titles.get(&id).map(|title| (id, title))) {
                    Some((id, title)) => ReportCell::Activity {
                        module: id.as_uuid(),
                        title: title.clone(),
                    },
                    None => ReportCell::value("course"),
                };
                vec![
                    ReportCell::person(account.as_uuid(), names.get(account)),
                    place,
                    ReportCell::Instant {
                        at: at(row, "first_at"),
                    },
                    ReportCell::Instant {
                        at: at(row, "last_at"),
                    },
                    ReportCell::Number {
                        number: i64::from(row.get::<i32, _>("times")),
                    },
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next,
            total: None,
        })
    }

    /// The people a report may tell of, those of the search when there is one.
    async fn found(&self, ask: &ReportAsk<'_>, users: &Users) -> Result<Option<Vec<Uuid>>> {
        let within: Option<Vec<PrincipalId>> = ask
            .people
            .map(|people| people.iter().copied().map(PrincipalId::from_uuid).collect());
        let Some(words) = ask.choices.search.as_deref() else {
            return Ok(ask.people.map(<[Uuid]>::to_vec));
        };
        let campus = ScopeId::from_uuid(ask.campus);
        let named = users.named_like(campus, words, within.as_deref(), NAMED).await?;
        Ok(Some(named.iter().map(PrincipalId::as_uuid).collect()))
    }

    /// Who takes part in a course and has not opened it for some days, by name, with when they last did.
    async fn absent_report(&self, ask: ReportAsk<'_>) -> Result<ReportPage> {
        let course = course_of(&ask)?;
        let there: Vec<Uuid> = self
            .courses
            .participants_of(course)
            .await?
            .iter()
            .map(PrincipalId::as_uuid)
            .collect();
        let rows: Vec<(Uuid, Option<time::OffsetDateTime>)> = sqlx::query_as(sql(format!(
            "select p.id, l.at from unnest($2::uuid[]) as p (id)
             left join {} l on l.course_id = $1 and l.account_id = p.id
             where ($3::uuid[] is null or p.id = any($3))
               and coalesce(l.at, '-infinity') < now() - make_interval(days => $4)",
            self.table("last_visit")
        )))
        .bind(course.as_uuid())
        .bind(&there)
        .bind(ask.people)
        .bind(i32::from(ask.choices.days.unwrap_or_default()))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let last: HashMap<Uuid, Timestamp> = rows
            .iter()
            .filter_map(|(person, at)| at.map(|at| (*person, Timestamp::from_offset_date_time(at))))
            .collect();
        let lines: Vec<_> = rows
            .iter()
            .map(|(person, _)| (*person, PrincipalId::from_uuid(*person)))
            .collect();
        let found = ask
            .services
            .service::<Users>()?
            .page_by_name(&lines, ask.choices.search.as_deref(), ask.page)
            .await?;
        let since = self.visits_since().await?;
        Ok(ReportPage {
            rows: found
                .lines
                .into_iter()
                .map(|line| {
                    let last = last.get(&line.key).map_or(ReportCell::NoneSince { since }, |at| {
                        ReportCell::Instant { at: *at }
                    });
                    vec![ReportCell::person(line.key, Some(&line.name)), last]
                })
                .collect(),
            next: found.next,
            total: Some(found.total),
        })
    }
}
