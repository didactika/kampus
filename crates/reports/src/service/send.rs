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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Sending the reports that are arranged: when one is due, each person it goes to is given a file of their own, read with
//! their own rights as any other, and is told once it is written. Whoever may no longer read it gets nothing, the others
//! still do, and whoever arranged it is told who was left out.

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{Day, Error, ErrorKind, Result, Timestamp};
use kampus_customise::settings::customise::time_zone;
use kampus_identity::http::HttpSettings;
use kampus_module::{ReportDeclaration, ReportFilter, ReportHolds, ServiceContext};
use kampus_notify::Notify;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::place::Place;
use super::schedule::{COLUMNS, schedule};
use crate::jobs::EXPORT_JOB;
use crate::settings::notifications::{NOT_SENT, SENT, STOPPED};
use crate::{EXPORT_LIFETIME, Every, ExportId, Reports, Schedule, ScheduleId, sql};

/// How many reports one run begins to send.
const BATCH: i64 = 100;

/// How many of those who were left out are named.
const NAMED: usize = 10;

/// Why somebody was left out who may not read the report when it is sent.
const NOT_READABLE: &str = "reports.not_readable";

/// The days a report that is sent tells of: the week or the month that ended before the day it is sent on.
fn period(every: Every, on: time::Date) -> Option<(Day, Day)> {
    let (from, to) = match every {
        Every::Week => {
            let monday = on - time::Duration::days(i64::from(on.weekday().number_days_from_monday()));
            (
                monday - time::Duration::weeks(1),
                monday - time::Duration::days(1),
            )
        }
        Every::Month => {
            let to = on.replace_day(1).ok()?.previous_day()?;
            (to.replace_day(1).ok()?, to)
        }
    };
    Some((Day::from_date(from), Day::from_date(to)))
}

/// Whether a report that is sent tells only of what happened since the last one: one that takes a period, but for those
/// that tell of month after month, of which one month alone says little.
fn by_period(declared: &ReportDeclaration) -> bool {
    declared
        .filters
        .iter()
        .any(|filter| matches!(filter, ReportFilter::Period))
        && !declared
            .columns
            .iter()
            .any(|column| column.holds == ReportHolds::Month)
}

/// The day an instant is in a time zone.
fn day_in(zone: &str, at: Timestamp) -> Result<time::Date> {
    let invalid = |_| Error::internal("reports.instant_invalid");
    let at: jiff::Timestamp = at.to_string().parse().map_err(invalid)?;
    let day = at.in_tz(zone).map_err(invalid)?.date();
    Ok(day.to_string().parse::<Day>()?.as_date())
}

impl Reports {
    /// Begins to send the reports that are due: a file waits for each person, and those of who may no longer read the
    /// report are written off at once. Returns how many it began.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn begin_sending(&self, services: &ServiceContext) -> Result<u64> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where next_at <= $1 order by next_at limit $2",
            self.table("schedule")
        )))
        .bind(self.clock.now().as_offset_date_time())
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let due = schedule(row, Vec::new());
            let scope = ScopeId::from_uuid(row.get("scope_id"));
            let owner = PrincipalId::from_uuid(row.get("owner_id"));
            if let Err(error) = self.send_one(&due, scope, owner, services).await {
                tracing::warn!(schedule = %due.id, %error, "a report was not sent");
                if error.kind() == ErrorKind::Unavailable {
                    return Err(error);
                }
            }
        }
        Ok(u64::try_from(rows.len()).unwrap_or(u64::MAX))
    }

    /// Begins to send one report that is due.
    async fn send_one(
        &self,
        due: &Schedule,
        scope: ScopeId,
        owner: PrincipalId,
        services: &ServiceContext,
    ) -> Result<()> {
        let place = self.place(scope).await?;
        let next = self.next_of(&place, due.every).await?;
        let Ok(declared) = self.declared(&due.report, place.kind()) else {
            return self.move_on(due, next).await;
        };
        let people: Vec<PrincipalId> = sqlx::query_scalar::<_, Uuid>(sql(format!(
            "select account_id from {} where schedule_id = $1",
            self.table("schedule_reader")
        )))
        .bind(due.id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .into_iter()
        .map(PrincipalId::from_uuid)
        .collect();
        let asked: Vec<PrincipalId> = people.iter().copied().chain([owner]).collect();
        let reading = self.reading(&place, declared, Some(&asked)).await?;
        if people.is_empty() || !reading.contains(&owner) {
            return self.stop(due, (&place, owner), services).await;
        }
        let mut choices = due.choices.clone();
        if by_period(declared) {
            let zone = time_zone(&self.settings, place.campus).await?;
            let days = period(due.every, day_in(&zone, self.clock.now())?);
            (choices.from, choices.to) = days.unzip();
        }
        let ids: Vec<Uuid> = people.iter().map(|_| ExportId::generate().as_uuid()).collect();
        let may: Vec<bool> = people.iter().map(|person| reading.contains(person)).collect();
        let accounts: Vec<Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let mut tx = self.db.begin().await?;
        let moved = sqlx::query(sql(format!(
            "update {} set next_at = $2, sending_at = $3 where id = $1 and next_at = $3",
            self.table("schedule")
        )))
        .bind(due.id.as_uuid())
        .bind(next.as_offset_date_time())
        .bind(due.next_at.as_offset_date_time())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if moved == 0 {
            return Ok(());
        }
        sqlx::query(sql(format!(
            "insert into {} (id, scope_id, report, requested_by, choices, schedule_id, sent_at, state, error, completed_at, expires_at)
             select one.id, $4, $5, one.account, $6, $7, $8,
                 case when one.may then 'pending' else 'failed' end, case when not one.may then $9 end,
                 case when not one.may then now() end, case when not one.may then $10::timestamptz end
             from unnest($1::uuid[], $2::uuid[], $3::bool[]) as one(id, account, may)",
            self.table("export")
        )))
        .bind(&ids)
        .bind(&accounts)
        .bind(&may)
        .bind(scope.as_uuid())
        .bind(declared.code)
        .bind(json!(choices))
        .bind(due.id.as_uuid())
        .bind(due.next_at.as_offset_date_time())
        .bind(NOT_READABLE)
        .bind(time::OffsetDateTime::now_utc() + EXPORT_LIFETIME)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        kampus_tasks::Tasks::new(self.db.clone())
            .enqueue_in(&mut tx, EXPORT_JOB, &json!({}), None)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Leaves a report that nobody offers now for the next time it is due.
    async fn move_on(&self, due: &Schedule, next: Timestamp) -> Result<()> {
        sqlx::query(sql(format!(
            "update {} set next_at = $2 where id = $1",
            self.table("schedule")
        )))
        .bind(due.id.as_uuid())
        .bind(next.as_offset_date_time())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(drop)
    }

    /// Sends a report no more: whoever arranged it may no longer read it, or nobody is left to receive it.
    async fn stop(
        &self,
        due: &Schedule,
        (place, owner): (&Place, PrincipalId),
        services: &ServiceContext,
    ) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where id = $1",
            self.table("schedule")
        )))
        .bind(due.id.as_uuid())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut about = self.about(place, &due.report, owner).await?;
        // It leads to no page: they may no longer read it.
        about["report"] = Value::Null;
        services
            .service::<Notify>()?
            .notify(STOPPED, owner, about, Some(&due.id.to_string()))
            .await
            .map(drop)
    }

    /// What a notice of a report says of it, in the language of whoever receives it.
    async fn about(&self, place: &Place, code: &str, reader: PrincipalId) -> Result<Value> {
        let language = self.language_of(reader, place.campus).await?;
        let name = self
            .declared(code, place.kind())
            .ok()
            .and_then(|declared| self.strings.text(&language, &declared.text()))
            .unwrap_or(code);
        let course = self.courses.named(&[place.scope]).await?.pop();
        Ok(json!({
            "report": code,
            "about": name,
            "course": place.course,
            "course_name": course.map(|course| course.name),
        }))
    }

    /// Tells somebody that a report that is sent to them is ready, with where it is read and who arranged it.
    pub(crate) async fn tell_sent(
        &self,
        (id, schedule, reader): (ExportId, ScheduleId, PrincipalId),
        (scope, code): (ScopeId, &str),
        services: &ServiceContext,
    ) -> Result<()> {
        let place = self.place(scope).await?;
        let owner: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select owner_id from {} where id = $1",
            self.table("schedule")
        )))
        .bind(schedule.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut about = self.about(&place, code, reader).await?;
        let owner = owner.map(PrincipalId::from_uuid).filter(|owner| *owner != reader);
        if let Some(owner) = owner
            && let Some(name) = self.users.names(&[owner]).await?.get(&owner)
        {
            let language = self.language_of(reader, place.campus).await?;
            let said = self
                .strings
                .text(&language, "reports.sent.by")
                .unwrap_or("{name}");
            about["by"] = json!(said.replace("{name}", name));
        }
        about["link"] = json!(address(services, &place, code));
        services
            .service::<Notify>()?
            .notify(SENT, reader, about, Some(&id.to_string()))
            .await
            .map(drop)
    }

    /// Ends the reports whose files are all written: whoever arranged one is told, once, whom it did not reach.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn end_sending(&self, services: &ServiceContext) -> Result<u64> {
        let rows = sqlx::query(sql(format!(
            "with ended as (
                 update {schedule} s set sending_at = null from {schedule} was
                 where was.id = s.id and s.sending_at is not null and not exists (
                     select 1 from {export} e where e.schedule_id = s.id and e.state = 'pending')
                 returning s.id, s.scope_id, s.report, s.owner_id, was.sending_at)
             select ended.id, ended.scope_id, ended.report, ended.owner_id, ended.sending_at,
                 array(select e.requested_by from {export} e
                     where e.schedule_id = ended.id and e.sent_at = ended.sending_at and e.state = 'failed') as missed
             from ended",
            schedule = self.table("schedule"),
            export = self.table("export")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let missed: Vec<PrincipalId> = row
                .get::<Vec<Uuid>, _>("missed")
                .into_iter()
                .map(PrincipalId::from_uuid)
                .collect();
            if missed.is_empty() {
                continue;
            }
            let owner = PrincipalId::from_uuid(row.get("owner_id"));
            let place = self.place(ScopeId::from_uuid(row.get("scope_id"))).await?;
            let names = self.users.names(&missed).await?;
            let mut names: Vec<&str> = names.values().map(String::as_str).collect();
            names.sort_unstable();
            names.truncate(NAMED);
            let mut about = self.about(&place, row.get("report"), owner).await?;
            about["people"] = json!(names.join(", "));
            about["count"] = json!(missed.len());
            let sent: time::OffsetDateTime = row.get("sending_at");
            let once = format!("{}:{}", row.get::<Uuid, _>("id"), sent.unix_timestamp());
            services
                .service::<Notify>()?
                .notify(NOT_SENT, owner, about, Some(&once))
                .await?;
        }
        Ok(u64::try_from(rows.len()).unwrap_or(u64::MAX))
    }
}

/// The address of the page of a report in the client, or none where there is no client.
fn address(services: &ServiceContext, place: &Place, code: &str) -> Option<String> {
    let client = services.service::<HttpSettings>().ok()?.client_url?;
    let client = client.trim_end_matches('/');
    Some(match place.course {
        Some(course) => format!("{client}/courses/{course}/reports/{code}"),
        None => format!("{client}/admin/reports/{code}"),
    })
}
