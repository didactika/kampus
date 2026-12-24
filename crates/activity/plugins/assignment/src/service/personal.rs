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

//! What the assignments keep about an account, for the privacy handler.

use kampus_access::PrincipalId;
use kampus_common::Result;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::files::{OF_GRADE, OF_WORK};
use super::sql;
use crate::Assignments;

impl Assignments {
    /// The work an account handed in with its grade and what happened to it, and what it graded of others, without who
    /// they are.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn of_account(&self, account: Uuid) -> Result<Value> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let rows = sqlx::query(sql(format!(
            "select s.id, g.id as grade, jsonb_build_object('module', s.course_module_id, 'attempt', s.attempt,
                    'state', s.state, 'text', s.text, 'declared_at', s.declared_at, 'handed_in_at', s.handed_in_at,
                    'returned_at', s.returned_at, 'grade', g.value, 'feedback', g.feedback, 'graded_at', g.graded_at,
                    'history', (select coalesce(jsonb_agg(jsonb_build_object('what', h.what, 'at', h.happened_at,
                         'grade_before', h.grade_before, 'grade_after', h.grade_after, 'note', h.note)
                         order by h.happened_at, h.id), '[]'::jsonb) from {} h where h.submission_id = s.id)) as told
             from {} s left join {} g on g.submission_id = s.id where s.account_id = $1 order by s.id",
            self.table("history"),
            self.table("submission"),
            self.table("grade")
        )))
        .bind(account)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let mut work = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut told: Value = row.get("told");
            told["files"] = json!(self.files_in(&mut conn, OF_WORK, row.get("id")).await?);
            if let Some(grade) = row.get::<Option<Uuid>, _>("grade") {
                told["feedback_files"] = json!(self.files_in(&mut conn, OF_GRADE, grade).await?);
            }
            work.push(told);
        }
        let given: Value = sqlx::query_scalar(sql(format!(
            "select coalesce(jsonb_agg(jsonb_build_object('module', s.course_module_id, 'grade', g.value,
                    'feedback', g.feedback, 'graded_at', g.graded_at) order by g.graded_at, g.id), '[]'::jsonb)
             from {} g join {} s on s.id = g.submission_id where g.graded_by = $1",
            self.table("grade"),
            self.table("submission")
        )))
        .bind(account)
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(json!({ "work": work, "graded": given }))
    }

    /// Deletes the work an account handed in, with its files and its grades, and leaves what it graded of others without
    /// its name; says how much it was.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn forget(&self, account: Uuid) -> Result<Value> {
        let mut tx = self.db.begin().await?;
        let rows = sqlx::query(sql(format!(
            "select s.id, g.id as grade from {} s left join {} g on g.submission_id = s.id
             where s.account_id = $1 order by s.id for update of s",
            self.table("submission"),
            self.table("grade")
        )))
        .bind(account)
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let owner = PrincipalId::from_uuid(account);
        for row in &rows {
            self.keep_files_in(&mut tx, (OF_WORK, row.get("id")), &[], owner)
                .await?;
            if let Some(grade) = row.get::<Option<Uuid>, _>("grade") {
                self.keep_files_in(&mut tx, (OF_GRADE, grade), &[], owner).await?;
            }
        }
        for (table, change) in [
            ("submission", "delete from {} where account_id = $1"),
            ("grade", "update {} set graded_by = null where graded_by = $1"),
            ("history", "update {} set by_id = null where by_id = $1"),
        ] {
            sqlx::query(sql(change.replace("{}", &self.table(table))))
                .bind(account)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(json!({ "submission": rows.len() }))
    }
}
