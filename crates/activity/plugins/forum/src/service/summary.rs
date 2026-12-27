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

//! What the list of the activities of a course tells of its forums, all at once: whether the person took part and, where
//! they lead, how many people did.

use std::collections::HashMap;

use kampus_activity::{ActivityFuture, ActivitySummary, OwnWork, SummaryAsk, TakingPartAsk, WhoTookPart};
use kampus_common::{Result, Timestamp};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::sql;
use crate::Forums;

/// Tells whether the person took part in each and how many people did.
pub(crate) fn read(ask: SummaryAsk<'_>) -> ActivityFuture<'_, HashMap<Uuid, ActivitySummary>> {
    Box::pin(async move { ask.services.service::<Forums>()?.summaries(ask).await })
}

/// Everybody with something written in a forum, with when they last wrote.
pub(crate) fn took_part(ask: TakingPartAsk<'_>) -> ActivityFuture<'_, Option<WhoTookPart>> {
    Box::pin(async move {
        let forums = ask.services.service::<Forums>()?;
        forums.took_part(ask.module).await.map(Some)
    })
}

impl Forums {
    /// Who has something written in a forum, with when they last wrote.
    async fn took_part(&self, module: Uuid) -> Result<WhoTookPart> {
        let rows = sqlx::query(sql(format!(
            "select account_id, last_at from {} where course_module_id = $1 and discussions + answers > 0",
            self.table("participant")
        )))
        .bind(module)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| {
                (
                    r.get("account_id"),
                    Timestamp::from_offset_date_time(r.get("last_at")),
                )
            })
            .collect())
    }

    /// The summaries of some forums.
    async fn summaries(&self, ask: SummaryAsk<'_>) -> Result<HashMap<Uuid, ActivitySummary>> {
        let mut told: HashMap<Uuid, ActivitySummary> = HashMap::new();
        if let Some(account) = ask.account {
            let rows = sqlx::query(sql(format!(
                "select course_module_id, last_at from {}
                 where course_module_id = any($1) and account_id = $2 and discussions + answers > 0",
                self.table("participant")
            )))
            .bind(ask.modules)
            .bind(account)
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            for module in ask.modules {
                told.entry(*module).or_default().mine = Some(OwnWork::Nothing);
            }
            for row in &rows {
                let summary = told.entry(row.get("course_module_id")).or_default();
                summary.mine = Some(OwnWork::HandedIn);
                summary.at = Some(Timestamp::from_offset_date_time(row.get("last_at")));
            }
        }
        let reviewed: Vec<Value> = ask
            .reviewed
            .iter()
            .map(|r| json!({ "module": r.module, "people": r.people }))
            .collect();
        let rows = sqlx::query(sql(format!(
            "select r.module, count(p.id) as people
             from jsonb_to_recordset($1) as r (module uuid, people uuid[])
             left join {} p on p.course_module_id = r.module and p.discussions + p.answers > 0
                 and (r.people is null or p.account_id = any(r.people))
             group by r.module",
            self.table("participant")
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
