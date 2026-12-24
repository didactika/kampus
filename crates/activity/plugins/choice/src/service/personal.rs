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

//! What the choices keep about an account, for the privacy handler.

use kampus_common::Result;
use serde_json::Value;
use uuid::Uuid;

use super::sql;
use crate::Choices;

impl Choices {
    /// What an account chose, each with the text of its option.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn of_account(&self, account: Uuid) -> Result<Value> {
        sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('module', a.course_module_id, 'option', o.text,
                    'answered_at', a.answered_at) order by a.answered_at, a.option_id), '[]'::jsonb)
             from {} a join {} o on o.course_module_id = a.course_module_id and o.id = a.option_id
             where a.account_id = $1",
            self.table("answer"),
            self.table("option")
        )))
        .bind(account)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Takes away what an account chose, and says how much it was.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn forget(&self, account: Uuid) -> Result<u64> {
        sqlx::query(sql(format!(
            "delete from {} where account_id = $1",
            self.table("answer")
        )))
        .bind(account)
        .execute(self.db.pool())
        .await
        .map(|done| done.rows_affected())
        .map_err(kampus_db::classify)
    }
}
