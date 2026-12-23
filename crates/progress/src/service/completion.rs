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

//! Completing a course: a queue and a job evaluate the people of a course when something they depend on changes, record
//! the completion, and revoke it when a criterion stops being met unless the course says completion is final.

use std::collections::BTreeMap;

use kampus_access::PrincipalId;
use kampus_common::Result;
use kampus_courses::{Course, CourseId};
use kampus_records::RecordId;
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::{Progress, events, sql};

/// How many people one run evaluates.
const BATCH: i64 = 200;

/// Someone waiting to be evaluated, with when they were queued.
type Waiting = (PrincipalId, time::OffsetDateTime);

impl Progress {
    /// Queues people of a course to be evaluated, and the job that does it when something new was queued. Someone queued
    /// already is queued again from now, so a change that arrives while they are being evaluated is not lost.
    pub(crate) async fn queue_course_in(
        &self,
        conn: &mut PgConnection,
        course: CourseId,
        accounts: &[PrincipalId],
    ) -> Result<()> {
        let mut ids: Vec<uuid::Uuid> = accounts.iter().map(PrincipalId::as_uuid).collect();
        ids.sort();
        ids.dedup();
        let queued: Vec<bool> = sqlx::query_scalar(sql(format!(
            "insert into {} (course_id, account_id, queued_at) select $1, unnest($2::uuid[]), clock_timestamp()
             on conflict (course_id, account_id) do update set queued_at = excluded.queued_at
             returning (xmax = 0) as fresh",
            self.table("course_pending")
        )))
        .bind(course.as_uuid())
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if queued.contains(&true) {
            kampus_tasks::Tasks::new(self.db.clone())
                .enqueue_in(conn, "progress.course_recalculate", &json!({}), None)
                .await?;
        }
        Ok(())
    }

    /// Queues one person of a course, for the listeners.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn queue_course(&self, course: CourseId, account: PrincipalId) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.queue_course_in(&mut tx, course, &[account]).await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Queues the people of the courses that require a course, after their progress in it changed.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn queue_requiring(&self, course: CourseId, account: PrincipalId) -> Result<()> {
        let requiring: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct c.course_id from {} c join {} k on k.criterion_id = c.id where k.required_course_id = $1",
            self.table("criterion"),
            self.table("criterion_course")
        )))
        .bind(course.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut tx = self.db.begin().await?;
        for other in requiring {
            self.queue_course_in(&mut tx, CourseId::from_uuid(other), &[account])
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Queues what rests on a grade record after it changed: its course module, where a pass grade decides how it ended,
    /// and everyone followed in its course when a criterion asks for a share of it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn queue_after_record(&self, record: RecordId) -> Result<()> {
        if let Some(module) = self.records.module_of_record(record).await? {
            let mut tx = self.db.begin().await?;
            self.queue_in(&mut tx, module).await?;
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        let course: Option<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select c.course_id from {} c join {} g on g.criterion_id = c.id where g.record_id = $1 limit 1",
            self.table("criterion"),
            self.table("criterion_grade")
        )))
        .bind(record.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if let Some(course) = course {
            let found = self.courses.course(CourseId::from_uuid(course)).await?;
            let people = self.tracked(&found).await?;
            let mut tx = self.db.begin().await?;
            self.queue_course_in(&mut tx, found.id, &people).await?;
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        Ok(())
    }

    /// Queues everyone followed in the courses whose criteria depend on time, for the daily job.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn queue_timed(&self) -> Result<u64> {
        let courses: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select distinct course_id from {} where kind in ('date', 'duration')",
            self.table("criterion")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut queued = 0;
        for course in courses {
            let Ok(found) = self.courses.course(CourseId::from_uuid(course)).await else {
                continue;
            };
            let people = self.tracked(&found).await?;
            queued += u64::try_from(people.len()).unwrap_or(0);
            let mut tx = self.db.begin().await?;
            self.queue_course_in(&mut tx, found.id, &people).await?;
            tx.commit().await.map_err(kampus_db::classify)?;
        }
        Ok(queued)
    }

    /// Evaluates the people queued, at most a batch per run, and returns how many it evaluated. Someone the course does
    /// not follow keeps what they had. The people of a course are assessed together with no transaction open, and the
    /// completion of each is written in a short one of its own. They leave the queue only once they are done, and only
    /// as they were queued when the run read them: a run that fails or a process that ends leaves them for the next one,
    /// and someone queued again meanwhile stays.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was not done stays queued.
    pub async fn recalculate_courses(&self) -> Result<u64> {
        let rows = sqlx::query(sql(format!(
            "select course_id, account_id, queued_at from {} order by queued_at limit $1",
            self.table("course_pending")
        )))
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut waiting: BTreeMap<CourseId, Vec<Waiting>> = BTreeMap::new();
        for row in &rows {
            waiting
                .entry(CourseId::from_uuid(row.get("course_id")))
                .or_default()
                .push((
                    PrincipalId::from_uuid(row.get("account_id")),
                    row.get("queued_at"),
                ));
        }
        for (course, people) in &waiting {
            self.recalculate_people(*course, people).await?;
        }
        Ok(u64::try_from(rows.len()).unwrap_or(u64::MAX))
    }

    /// Evaluates some people queued in a course and takes them out of the queue.
    async fn recalculate_people(&self, course: CourseId, waiting: &[Waiting]) -> Result<()> {
        let people: Vec<PrincipalId> = waiting.iter().map(|(account, _)| *account).collect();
        if let Ok(found) = self.courses.course(course).await {
            let tracked: Vec<PrincipalId> = self.tracked_among(&found, &people).await?.into_iter().collect();
            let assessment = self.assess(&found, &tracked).await?;
            let (_, is_final) = self.setting(found.id).await?;
            for account in tracked {
                let mut tx = self.db.begin().await?;
                self.apply_in(&mut tx, &found, account, assessment.met(account), is_final)
                    .await?;
                tx.commit().await.map_err(kampus_db::classify)?;
            }
        }
        let ids: Vec<uuid::Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let queued: Vec<time::OffsetDateTime> = waiting.iter().map(|(_, at)| *at).collect();
        sqlx::query(sql(format!(
            "with done as materialized (
                     select q.account_id from {t} q
                     join unnest($2::uuid[], $3::timestamptz[]) as d(account_id, queued_at)
                         on d.account_id = q.account_id and d.queued_at = q.queued_at
                     where q.course_id = $1 order by q.account_id for update of q
                 )
                 delete from {t} q using done where q.course_id = $1 and q.account_id = done.account_id",
            t = self.table("course_pending")
        )))
        .bind(course.as_uuid())
        .bind(&ids)
        .bind(&queued)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// Records whether a person completed a course: a completion when they meet it, a revocation when they no
    /// longer do and completion is not final.
    async fn apply_in(
        &self,
        conn: &mut PgConnection,
        course: &Course,
        account: PrincipalId,
        met: bool,
        is_final: bool,
    ) -> Result<()> {
        let current: Option<String> = sqlx::query_scalar(sql(format!(
            "select state from {} where course_id = $1 and account_id = $2 for update",
            self.table("course_state")
        )))
        .bind(course.id.as_uuid())
        .bind(account.as_uuid())
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let completed = current.as_deref() == Some("completed");
        let change = match (met, completed) {
            (true, false) => Some(("completed", events::COURSE_COMPLETED)),
            (false, true) if !is_final => Some(("in_progress", events::COURSE_REVOKED)),
            _ => None,
        };
        let Some((state, code)) = change else {
            if current.is_none() {
                sqlx::query(sql(format!(
                    "insert into {} (course_id, account_id, state) values ($1, $2, 'in_progress') on conflict do nothing",
                    self.table("course_state")
                )))
                .bind(course.id.as_uuid())
                .bind(account.as_uuid())
                .execute(&mut *conn)
                .await
                .map_err(kampus_db::classify)?;
            }
            return Ok(());
        };
        sqlx::query(sql(format!(
            "insert into {t} (course_id, account_id, state, completed_at, revoked_at)
             values ($1, $2, $3, case when $3 = 'completed' then now() end, case when $3 = 'in_progress' then now() end)
             on conflict (course_id, account_id) do update set state = excluded.state,
                 completed_at = case when excluded.state = 'completed' then now() else {t}.completed_at end,
                 revoked_at = case when excluded.state = 'in_progress' then now() else {t}.revoked_at end,
                 version = {t}.version + 1",
            t = self.table("course_state")
        )))
        .bind(course.id.as_uuid())
        .bind(account.as_uuid())
        .bind(state)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (id, course_id, account_id, event, cause) values ($1, $2, $3, $4, 'criteria')",
            self.table("course_history")
        )))
        .bind(uuid::Uuid::now_v7())
        .bind(course.id.as_uuid())
        .bind(account.as_uuid())
        .bind(if state == "completed" {
            "completed"
        } else {
            "revoked"
        })
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.publish_course_in(conn, code, course, Some(account), None)
            .await
    }
}
