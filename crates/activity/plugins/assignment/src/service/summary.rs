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

//! What the list of the activities of a course tells of its assignments, all at once.

use std::collections::HashMap;

use kampus_activity::{ActivityFuture, ActivitySummary, OwnWork, SummaryAsk};
use kampus_common::{Result, Timestamp};
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use super::sql;
use super::store::state;
use crate::{Assignments, State};

/// Tells where the work of the person stands in each and, where they look at the work of others, how many people handed
/// theirs in and how many wait for a grade.
pub(crate) fn read(ask: SummaryAsk<'_>) -> ActivityFuture<'_, HashMap<Uuid, ActivitySummary>> {
    Box::pin(async move { ask.services.service::<Assignments>()?.summaries(ask).await })
}

/// Where a piece of work stands, and since when. Whether it was graded is not told, as its author may not read the grade
/// yet.
fn own(row: &PgRow) -> (OwnWork, Option<time::OffsetDateTime>) {
    match state(row) {
        State::Draft if row.get("blank") => (OwnWork::Nothing, None),
        State::Draft => (OwnWork::Started, row.get("changed_at")),
        State::Submitted => (OwnWork::HandedIn, row.get("handed_in_at")),
        State::Returned => (OwnWork::Returned, row.get("returned_at")),
    }
}

impl Assignments {
    /// The summaries of some assignments.
    async fn summaries(&self, ask: SummaryAsk<'_>) -> Result<HashMap<Uuid, ActivitySummary>> {
        let mut told: HashMap<Uuid, ActivitySummary> = HashMap::new();
        if let Some(account) = ask.account {
            let rows = sqlx::query(sql(format!(
                "select s.course_module_id, s.state, s.changed_at, s.handed_in_at, s.returned_at,
                        s.text is null and not exists (select 1 from {} f where f.submission_id = s.id) as blank
                 from {} s where s.course_module_id = any($1) and s.account_id = $2",
                self.table("submission_file"),
                self.table("submission")
            )))
            .bind(ask.modules)
            .bind(account)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            let rows: HashMap<Uuid, &PgRow> = rows
                .iter()
                .map(|row| (row.get("course_module_id"), row))
                .collect();
            for module in ask.modules {
                let (mine, at) = rows.get(module).map_or((OwnWork::Nothing, None), |row| own(row));
                let summary = told.entry(*module).or_default();
                summary.mine = Some(mine);
                summary.at = at.map(Timestamp::from_offset_date_time);
            }
        }
        let reviewed: Vec<Value> = ask
            .reviewed
            .iter()
            .map(|r| json!({ "module": r.module, "people": r.people }))
            .collect();
        let rows = sqlx::query(sql(format!(
            "select r.module, count(s.id) as handed_in,
                    count(s.id) filter (where g.id is null or g.graded_at < s.handed_in_at) as to_grade
             from jsonb_to_recordset($1) as r (module uuid, people uuid[])
             left join {} s on s.course_module_id = r.module and s.state = 'submitted'
                 and (r.people is null or s.account_id = any(r.people))
             left join {} g on g.submission_id = s.id
             group by r.module",
            self.table("submission"),
            self.table("grade")
        )))
        .bind(Value::Array(reviewed))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let summary = told.entry(row.get("module")).or_default();
            summary.handed_in = Some(row.get("handed_in"));
            summary.to_grade = Some(row.get("to_grade"));
        }
        Ok(told)
    }
}
