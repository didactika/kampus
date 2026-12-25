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

//! What the list of the activities of a course tells of its choices, all at once.

use std::collections::HashMap;

use kampus_activity::{ActivityFuture, ActivitySummary, OwnWork, SummaryAsk};
use kampus_common::{Result, Timestamp};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::sql;
use crate::Choices;

/// Tells whether the person chose in each and, where they look at the answers, how many people did.
pub(crate) fn read(ask: SummaryAsk<'_>) -> ActivityFuture<'_, HashMap<Uuid, ActivitySummary>> {
    Box::pin(async move { ask.services.service::<Choices>()?.summaries(ask).await })
}

impl Choices {
    /// The summaries of some choices.
    async fn summaries(&self, ask: SummaryAsk<'_>) -> Result<HashMap<Uuid, ActivitySummary>> {
        let mut told: HashMap<Uuid, ActivitySummary> = HashMap::new();
        if let Some(account) = ask.account {
            let rows = sqlx::query(sql(format!(
                "select course_module_id, max(answered_at) as at from {}
                 where course_module_id = any($1) and account_id = $2 group by course_module_id",
                self.table("answer")
            )))
            .bind(ask.modules)
            .bind(account)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            let mut since: HashMap<Uuid, time::OffsetDateTime> = rows
                .iter()
                .map(|row| (row.get("course_module_id"), row.get("at")))
                .collect();
            for module in ask.modules {
                let at = since.remove(module);
                let summary = told.entry(*module).or_default();
                summary.mine = Some(at.map_or(OwnWork::Nothing, |_| OwnWork::HandedIn));
                summary.at = at.map(Timestamp::from_offset_date_time);
            }
        }
        let reviewed: Vec<Value> = ask
            .reviewed
            .iter()
            .map(|r| json!({ "module": r.module, "people": r.people }))
            .collect();
        let rows = sqlx::query(sql(format!(
            "select r.module, count(distinct a.account_id) as people
             from jsonb_to_recordset($1) as r (module uuid, people uuid[])
             left join {} a on a.course_module_id = r.module and (r.people is null or a.account_id = any(r.people))
             group by r.module",
            self.table("answer")
        )))
        .bind(Value::Array(reviewed))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            told.entry(row.get("module")).or_default().handed_in = Some(row.get("people"));
        }
        Ok(told)
    }
}
