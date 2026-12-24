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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Re-evaluation after the rules of a course module change: the course module is queued, and a job
//! evaluates everyone who did something on it or has a grade, leaving the decisions of teachers as they are.

use std::collections::HashSet;

use kampus_access::PrincipalId;
use kampus_activities::ModuleId;
use kampus_common::{ErrorKind, Result};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::{Progress, sql};

/// How many course modules one run takes.
const BATCH: u64 = 20;

/// How many people one transaction evaluates.
const CHUNK: usize = 100;

impl Progress {
    /// Queues a course module for re-evaluation, and a job to do it when it was not queued yet. A course module
    /// already queued is queued again from now, so a change that arrives while it is being evaluated is not lost.
    pub(crate) async fn queue_in(&self, conn: &mut PgConnection, module: ModuleId) -> Result<()> {
        let queued = sqlx::query(sql(format!(
            "insert into {} (course_module_id) values ($1) on conflict do nothing",
            self.table("pending")
        )))
        .bind(module.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if queued > 0 {
            kampus_tasks::Tasks::new(self.db.clone())
                .enqueue_in(conn, "progress.recalculate", &json!({}), None)
                .await?;
        } else {
            self.requeue_in(conn, module).await?;
        }
        Ok(())
    }

    /// Puts a queued course module at the end of the queue, from now.
    async fn requeue_in(&self, conn: &mut PgConnection, module: ModuleId) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set queued_at = now() where course_module_id = $1",
            self.table("pending")
        )))
        .bind(module.as_uuid())
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// Re-evaluates the people of the course modules queued, at most a batch of course modules per run; returns
    /// how many it did. Each course module is evaluated a chunk of people at a time, each chunk committed on its
    /// own, so nobody waits long for the states it holds, and it leaves the queue only once all its people are
    /// done: a run that stops halfway, or a process that ends, leaves it queued for the next one. A course module
    /// that fails goes to the end of the queue; one that no longer exists leaves it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn recalculate(&self) -> Result<u64> {
        let mut done = 0;
        while done < BATCH {
            let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
            let oldest = sqlx::query(sql(format!(
                "select course_module_id, queued_at from {} order by queued_at limit 1",
                self.table("pending")
            )))
            .fetch_optional(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            let Some(oldest) = oldest else {
                break;
            };
            let module = ModuleId::from_uuid(oldest.get("course_module_id"));
            let queued_at: time::OffsetDateTime = oldest.get("queued_at");
            let people = self.people_in(&mut conn, module).await?;
            drop(conn);
            match self.evaluate_people(module, &people).await {
                Ok(()) => self.dequeue(module, Some(queued_at)).await?,
                Err(error) if error.kind() == ErrorKind::NotFound => self.dequeue(module, None).await?,
                Err(error) => {
                    let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
                    self.requeue_in(&mut conn, module).await?;
                    return Err(error);
                }
            }
            done += 1;
        }
        Ok(done)
    }

    /// Takes a course module out of the queue: only as it was queued when its evaluation began, so one queued
    /// again meanwhile stays for the next run; or whatever it holds when there is nothing left to evaluate.
    async fn dequeue(&self, module: ModuleId, queued_at: Option<time::OffsetDateTime>) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where course_module_id = $1 and ($2::timestamptz is null or queued_at = $2)",
            self.table("pending")
        )))
        .bind(module.as_uuid())
        .bind(queued_at)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// Everyone who did something on a course module or has a grade on it, always in the same order, so two
    /// transactions that evaluate the same people never wait on each other.
    async fn people_in(&self, conn: &mut PgConnection, module: ModuleId) -> Result<Vec<PrincipalId>> {
        let mut people: HashSet<PrincipalId> = HashSet::new();
        let known: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where course_module_id = $1
             union select account_id from {} where course_module_id = $1
             union select account_id from {} where course_module_id = $1
             union select account_id from {} where course_module_id = $1",
            self.table("signal"),
            self.table("activity_state"),
            self.table("type_signal"),
            self.table("activity_exception")
        )))
        .bind(module.as_uuid())
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        people.extend(known.into_iter().map(PrincipalId::from_uuid));
        people.extend(self.records.graded_accounts_in(conn, module).await?);
        let mut people: Vec<PrincipalId> = people.into_iter().collect();
        people.sort_by_key(PrincipalId::as_uuid);
        Ok(people)
    }

    /// Evaluates people on a course module a chunk at a time, each chunk in a transaction of its own.
    async fn evaluate_people(&self, module: ModuleId, people: &[PrincipalId]) -> Result<()> {
        for chunk in people.chunks(CHUNK) {
            let mut tx = self.db.begin().await?;
            for person in chunk {
                self.evaluate_in(&mut tx, module, *person, "rules_changed")
                    .await?;
            }
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        Ok(())
    }
}
