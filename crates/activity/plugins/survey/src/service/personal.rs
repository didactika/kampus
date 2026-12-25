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

//! What the surveys keep about an account, for the privacy handler.

use kampus_common::Result;
use serde_json::Value;
use uuid::Uuid;

use super::sql;
use crate::Surveys;

impl Surveys {
    /// What an account answered with their name, each answer with the text of its question; what they wrote and did not
    /// send; and the surveys they took part in.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn of_account(&self, account: Uuid) -> Result<Value> {
        sqlx::query_scalar(sql(format!(
            "select jsonb_build_object(
                'responses', coalesce((select jsonb_agg(jsonb_build_object('module', r.course_module_id,
                    'submitted_at', r.submitted_at,
                    'answers', (select coalesce(jsonb_agg(jsonb_build_object('question', q.text,
                        'answer', coalesce(a.text, a.number::text, (select o ->> 'text'
                            from jsonb_array_elements(q.settings -> 'options') o where o ->> 'id' = a.option_key::text)))
                        order by q.position), '[]'::jsonb)
                        from {answer} a join {question} q on q.id = a.question_id where a.response_id = r.id))
                    order by r.submitted_at, r.id) from {response} r where r.account_id = $1), '[]'::jsonb),
                'drafts', coalesce((select jsonb_agg(jsonb_build_object('module', d.course_module_id,
                    'saved_at', d.saved_at, 'answers', d.answers) order by d.saved_at)
                    from {draft} d where d.account_id = $1), '[]'::jsonb),
                'took_part', coalesce((select jsonb_agg(jsonb_build_object('module', p.course_module_id,
                    'times', p.times, 'last_at', p.last_at) order by p.last_at)
                    from {participation} p where p.account_id = $1), '[]'::jsonb))",
            answer = self.table("answer"),
            question = self.table("question"),
            response = self.table("response"),
            draft = self.table("draft"),
            participation = self.table("participation"),
        )))
        .bind(account)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Takes away what an account answered with their name, what they had not sent and that they took part; says how many
    /// responses there were.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn forget(&self, account: Uuid) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        let mut erased = 0;
        for (name, counts) in [("draft", false), ("participation", false), ("response", true)] {
            let done = sqlx::query(sql(format!(
                "delete from {} where account_id = $1",
                self.table(name)
            )))
            .bind(account)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            if counts {
                erased += done.rows_affected();
            }
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(erased)
    }
}
