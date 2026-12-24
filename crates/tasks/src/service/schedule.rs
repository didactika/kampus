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
// @package   kampus-tasks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Schedules: modules declare them with a default rule, operators may change the rule, its time zone or
//! disable it, and each firing is a tick unique per schedule and instant, so several schedulers never
//! enqueue the same run twice.

use kampus_common::{Error, ErrorKind, Result, Timestamp};
use kampus_module::Module;
use kampus_module::http::Authority;
use serde_json::json;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};

use super::instant;
use crate::events::{SCHEDULE_CHANGED, SCHEDULE_RUN};
use crate::permissions::JOB_MANAGE;
use crate::support::cron::Rule;
use crate::{Schedule, ScheduleId, Tasks, sql};

/// A kampus instant as a `jiff` one.
fn to_jiff(at: Timestamp) -> Result<jiff::Timestamp> {
    jiff::Timestamp::from_second(at.as_offset_date_time().unix_timestamp())
        .map_err(|_| Error::internal("tasks.instant_invalid"))
}

/// A `jiff` instant as a kampus one.
fn from_jiff(at: jiff::Timestamp) -> Result<Timestamp> {
    time::OffsetDateTime::from_unix_timestamp(at.as_second())
        .map(Timestamp::from_offset_date_time)
        .map_err(|_| Error::internal("tasks.instant_invalid"))
}

/// The next run of a rule after an instant.
fn next_run(cron: &str, time_zone: &str, after: Timestamp) -> Result<Timestamp> {
    from_jiff(Rule::parse(cron, time_zone)?.next_after(to_jiff(after)?)?)
}

/// Whether a rule says when something is done, and there is a time when it is: what [`Tasks::sync_declarations`] asks of
/// a declared schedule.
#[must_use]
pub fn is_rule(cron: &str, time_zone: &str) -> bool {
    next_run(
        cron,
        time_zone,
        kampus_common::Clock::now(&kampus_common::SystemClock),
    )
    .is_ok()
}

/// A schedule from its row.
fn schedule(row: &PgRow) -> Schedule {
    Schedule {
        id: ScheduleId::from_uuid(row.get("id")),
        type_code: row.get("type_code"),
        cron: row.get("cron"),
        time_zone: row.get("time_zone"),
        enabled: row.get("enabled"),
        next_run_at: instant(row, "next_run_at")
            .unwrap_or_else(|| Timestamp::from_offset_date_time(time::OffsetDateTime::UNIX_EPOCH)),
        last_run_at: instant(row, "last_run_at"),
        version: row.get("version"),
    }
}

/// The columns of a schedule.
const COLUMNS: &str = "id, type_code, cron, time_zone, enabled, next_run_at, last_run_at, version";

impl Tasks {
    /// Brings what the modules of the build declare into the database: their job types, retiring those
    /// no module declares, and their schedules, which keep the rule an operator set.
    ///
    /// # Errors
    ///
    /// `validation` for a declared schedule whose rule does not parse or whose job is not declared.
    pub async fn sync_declarations(&self, modules: &[&Module], now: Timestamp) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let mut codes = Vec::new();
        for module in modules {
            for job in module.jobs {
                codes.push(job.code.to_owned());
                sqlx::query(sql(format!(
                    "insert into {} (code, module, summary, max_attempts, backoff_seconds, timeout_seconds, concurrency)
                     values ($1, $2, $3, $4, $5, $6, $7)
                     on conflict (code) do update set module = excluded.module, summary = excluded.summary,
                     max_attempts = excluded.max_attempts, backoff_seconds = excluded.backoff_seconds,
                     timeout_seconds = excluded.timeout_seconds, concurrency = excluded.concurrency, retired_at = null",
                    self.table("job_type")
                )))
                .bind(job.code)
                .bind(module.name)
                .bind(job.summary)
                .bind(i32::from(job.max_attempts))
                .bind(i64::from(job.backoff_seconds))
                .bind(i64::from(job.timeout_seconds))
                .bind(job.concurrency)
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
        }
        sqlx::query(sql(format!(
            "update {} set retired_at = now() where not (code = any($1)) and retired_at is null",
            self.table("job_type")
        )))
        .bind(&codes)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        for module in modules {
            for declared in module.schedules {
                if !codes.iter().any(|c| c == declared.job) {
                    return Err(Error::validation("tasks.schedule_job_unknown", vec![])
                        .with_param("job", declared.job));
                }
                let next = next_run(declared.cron, declared.time_zone, now)?;
                sqlx::query(sql(format!(
                    "insert into {} (id, type_code, cron, time_zone, next_run_at) values ($1, $2, $3, $4, $5)
                     on conflict (type_code) do nothing",
                    self.table("schedule")
                )))
                .bind(uuid::Uuid::now_v7())
                .bind(declared.job)
                .bind(declared.cron)
                .bind(declared.time_zone)
                .bind(next.as_offset_date_time())
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
            }
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Every schedule of a job the modules of the build declare, by job type.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn schedules(&self) -> Result<Vec<Schedule>> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} s where exists
                 (select 1 from {} t where t.code = s.type_code and t.retired_at is null) order by type_code",
            self.table("schedule"),
            self.table("job_type")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(schedule).collect())
    }

    /// Changes the rule, time zone or state of a schedule; the change keeps who made it.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown job type, `validation` for a rule that does not parse.
    pub async fn change_schedule(
        &self,
        type_code: &str,
        cron: &str,
        time_zone: &str,
        enabled: bool,
        changed_by: &str,
    ) -> Result<Schedule> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.change_schedule_in(&mut conn, type_code, (cron, time_zone, enabled), changed_by)
            .await
    }

    /// Changes a schedule for an operator, telling who did it, how it was and how it is.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `tasks.job.manage` in every campus, `not_found` for an unknown schedule,
    /// `precondition_failed` (`tasks.schedule_changed`) when it is not at the version given any more, `validation` for a
    /// rule that does not parse.
    pub async fn change_schedule_for(
        &self,
        operator: &dyn Authority,
        id: ScheduleId,
        version: i32,
        change: (Option<&str>, Option<&str>, Option<bool>),
    ) -> Result<Schedule> {
        operator.require_everywhere(JOB_MANAGE).await?;
        let mut tx = self.db.begin().await?;
        let before = self.schedule_in(&mut tx, id).await?;
        if before.version != version {
            return Err(Error::new(
                ErrorKind::PreconditionFailed,
                "tasks.schedule_changed",
            ));
        }
        let (cron, time_zone, enabled) = change;
        let rule = (
            cron.map_or(before.cron.as_str(), str::trim),
            time_zone.unwrap_or(&before.time_zone),
            enabled.unwrap_or(before.enabled),
        );
        let after = self
            .change_schedule_in(&mut tx, &before.type_code, rule, "administrator")
            .await?;
        let told = |s: &Schedule| json!({ "cron": s.cron, "time_zone": s.time_zone, "enabled": s.enabled });
        if told(&before) != told(&after) {
            let payload = json!({ "type": before.type_code, "before": told(&before), "after": told(&after) });
            operator
                .tell_in(&mut tx, SCHEDULE_CHANGED, Some(id.as_uuid()), payload)
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(after)
    }

    /// Queues the job of a schedule now, for an operator, telling who did it.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `tasks.job.manage` in every campus, `not_found` for an unknown schedule.
    pub async fn run_now_for(&self, operator: &dyn Authority, id: ScheduleId) -> Result<crate::Job> {
        operator.require_everywhere(JOB_MANAGE).await?;
        let mut tx = self.db.begin().await?;
        let schedule = self.schedule_in(&mut tx, id).await?;
        let job = self
            .enqueue_in(&mut tx, &schedule.type_code, &json!({}), None)
            .await?;
        self.tell_in(&mut tx, operator, SCHEDULE_RUN, job).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.job(job).await.map(|(job, _)| job)
    }

    /// A schedule of a job the build declares, held until the transaction ends.
    async fn schedule_in(&self, conn: &mut PgConnection, id: ScheduleId) -> Result<Schedule> {
        sqlx::query(sql(format!(
            "select {COLUMNS} from {} s where id = $1 and exists
                 (select 1 from {} t where t.code = s.type_code and t.retired_at is null) for update of s",
            self.table("schedule"),
            self.table("job_type")
        )))
        .bind(id.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .map(|row| schedule(&row))
        .ok_or_else(|| Error::not_found("tasks.schedule_not_found"))
    }

    /// Writes the rule, time zone and state of a schedule, on the caller's connection.
    async fn change_schedule_in(
        &self,
        conn: &mut PgConnection,
        type_code: &str,
        (cron, time_zone, enabled): (&str, &str, bool),
        changed_by: &str,
    ) -> Result<Schedule> {
        let now: time::OffsetDateTime = sqlx::query_scalar(sql("select now()".to_owned()))
            .fetch_one(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        let next = next_run(cron, time_zone, Timestamp::from_offset_date_time(now))?;
        sqlx::query(sql(format!(
            "update {} set cron = $2, time_zone = $3, enabled = $4, next_run_at = $5, changed_by = $6,
             version = version + 1 where type_code = $1 returning {COLUMNS}",
            self.table("schedule")
        )))
        .bind(type_code)
        .bind(cron)
        .bind(time_zone)
        .bind(enabled)
        .bind(next.as_offset_date_time())
        .bind(changed_by)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .map(|row| schedule(&row))
        .ok_or_else(|| Error::not_found("tasks.schedule_not_found"))
    }

    /// Enqueues a run of a scheduled job now, outside its rule.
    ///
    /// # Errors
    ///
    /// `validation` for an unknown job type.
    pub async fn run_now(&self, type_code: &str) -> Result<crate::JobId> {
        self.enqueue(type_code, &json!({}), None).await
    }

    /// Fires the schedules that are due: each one records its tick, enqueues its job in the same
    /// transaction, and moves to its next run. A tick that exists already, fired by another scheduler, is
    /// left alone, and so is a schedule whose job no module declares any more. Returns how many jobs were enqueued.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tick(&self) -> Result<usize> {
        let mut enqueued = 0;
        loop {
            let mut tx = self.db.begin().await?;
            let due = sqlx::query(sql(format!(
                "select s.id, s.type_code, s.cron, s.time_zone, s.next_run_at, now() as now from {} s
                 join {} t on t.code = s.type_code and t.retired_at is null
                 where s.enabled and s.next_run_at <= now() order by s.next_run_at, s.id limit 1
                 for update of s skip locked",
                self.table("schedule"),
                self.table("job_type")
            )))
            .fetch_optional(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            let Some(row) = due else {
                return Ok(enqueued);
            };
            let id: uuid::Uuid = row.get("id");
            let at: time::OffsetDateTime = row.get("next_run_at");
            let type_code: String = row.get("type_code");
            let fresh = sqlx::query(sql(format!(
                "insert into {} (schedule_id, at) values ($1, $2) on conflict do nothing",
                self.table("schedule_tick")
            )))
            .bind(id)
            .bind(at)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?
            .rows_affected()
                == 1;
            if fresh {
                let job = self.enqueue_in(&mut tx, &type_code, &json!({}), None).await?;
                sqlx::query(sql(format!(
                    "update {} set job_id = $3 where schedule_id = $1 and at = $2",
                    self.table("schedule_tick")
                )))
                .bind(id)
                .bind(at)
                .bind(job.as_uuid())
                .execute(&mut *tx)
                .await
                .map_err(kampus_db::classify)?;
                enqueued += 1;
            }
            let now = Timestamp::from_offset_date_time(row.get("now"));
            let next = next_run(
                &row.get::<String, _>("cron"),
                &row.get::<String, _>("time_zone"),
                now,
            )?;
            sqlx::query(sql(format!(
                "update {} set next_run_at = $2, last_run_at = $3 where id = $1",
                self.table("schedule")
            )))
            .bind(id)
            .bind(next.as_offset_date_time())
            .bind(at)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            tx.commit().await.map_err(kampus_db::classify)?;
        }
    }
}
