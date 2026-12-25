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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! How many people were enrolled each month in the courses of a campus, for the report of enrolments.

use kampus_access::ScopeId;
use kampus_common::{Cursor, Day, Result};
use kampus_module::{ReportAsk, ReportCell, ReportFuture, ReportPage};
use uuid::Uuid;

use crate::{Enrol, sql};

/// Reads the report.
pub(crate) fn report(ask: ReportAsk<'_>) -> ReportFuture<'_> {
    Box::pin(async move { ask.services.service::<Enrol>()?.monthly(ask).await })
}

impl Enrol {
    /// The enrolments made in each month, the latest first and from the first one to now, whatever became of them since.
    async fn monthly(&self, ask: ReportAsk<'_>) -> Result<ReportPage> {
        let courses: Vec<Uuid> = self
            .courses
            .courses_of(ScopeId::from_uuid(ask.campus), None)
            .await?
            .iter()
            .filter_map(|named| named.course.map(|course| course.as_uuid()))
            .collect();
        let after = ask.page.after().map(Cursor::day).transpose()?;
        let limit = usize::try_from(ask.page.limit()).unwrap_or(usize::MAX);
        let mut rows: Vec<(time::Date, i64, i64, i64)> = sqlx::query_as(sql(format!(
            "with made as (
                 select date_trunc('month', e.created_at at time zone $2) as month, count(*) as made,
                        count(distinct e.account_id) as people, count(distinct i.course_id) as courses
                 from {} e join {} i on i.id = e.instance_id where i.course_id = any($1) group by 1
             )
             select m.month::date, coalesce(made, 0), coalesce(people, 0), coalesce(courses, 0)
             from generate_series((select min(month) from made), date_trunc('month', now() at time zone $2),
                 interval '1 month') as m (month)
             left join made on made.month = m.month
             where ($3::date is null or m.month >= date_trunc('month', $3::date))
               and ($4::date is null or m.month <= $4) and ($5::date is null or m.month < $5)
             order by m.month desc limit $6",
            self.table("enrolment"),
            self.table("instance")
        )))
        .bind(&courses)
        .bind(ask.time_zone)
        .bind(ask.choices.from.map(Day::as_date))
        .bind(ask.choices.to.map(Day::as_date))
        .bind(after.map(Day::as_date))
        .bind(i64::from(ask.page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = rows
            .last()
            .filter(|_| more)
            .map(|row| Cursor::at_day(Day::from_date(row.0)));
        let rows = rows
            .into_iter()
            .map(|(month, made, people, courses)| {
                vec![
                    ReportCell::Day {
                        day: Day::from_date(month),
                    },
                    ReportCell::Number { number: made },
                    ReportCell::Number { number: people },
                    ReportCell::Number { number: courses },
                ]
            })
            .collect();
        Ok(ReportPage {
            rows,
            next,
            total: None,
        })
    }
}
