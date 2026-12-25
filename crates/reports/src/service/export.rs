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

//! Reports taken to a file: somebody who may read one and take it asks, a job writes it with what they may read at that
//! moment, the file is theirs alone, and it goes after a week.

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, ErrorKind, PageRequest, Result, Timestamp};
use kampus_customise::settings::customise::{DEFAULT_LANGUAGE, time_zone};
use kampus_files::{FileId, Files};
use kampus_module::{ReportChoices, ServiceContext};
use serde_json::json;
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use super::csv::Sheet;
use super::read::checked;
use crate::jobs::EXPORT_JOB;
use crate::permissions::EXPORT;
use crate::settings::files::EXPORT_AREA;
use crate::{Export, ExportId, ExportState, Reports, ScheduleId, sql};

/// How long a file stays.
pub const EXPORT_LIFETIME: time::Duration = time::Duration::days(7);

/// How many files one run writes.
const BATCH: i64 = 20;

/// How many files of a person may wait to be written at once.
const WAITING: i64 = 5;

/// How many rows a file has at most.
const MOST_ROWS: usize = 500_000;

/// The columns of a file that was asked for.
const COLUMNS: &str =
    "id, report, choices, state, rows, file_id, error, schedule_id, created_at, completed_at, expires_at";

/// The choices as stored; those of an older form that is no longer read are none.
fn choices(row: &PgRow) -> ReportChoices {
    serde_json::from_value(row.get("choices")).unwrap_or_default()
}

/// A file that was asked for, from its row.
fn export(row: &PgRow) -> Export {
    let instant = |column: &str| {
        row.get::<Option<time::OffsetDateTime>, _>(column)
            .map(Timestamp::from_offset_date_time)
    };
    Export {
        id: ExportId::from_uuid(row.get("id")),
        report: row.get("report"),
        choices: choices(row),
        sent: row.get::<Option<Uuid>, _>("schedule_id").is_some(),
        state: ExportState::from_stored(row.get("state")),
        rows: row.get("rows"),
        file: row.get("file_id"),
        error: row.get("error"),
        created_at: Timestamp::from_offset_date_time(row.get("created_at")),
        completed_at: instant("completed_at"),
        expires_at: instant("expires_at"),
    }
}

/// Who asks for a file, which is a person as themselves.
pub(super) fn person(actor: &Actor) -> Result<PrincipalId> {
    match actor {
        Actor::Principal(person) => Ok(*person),
        Actor::ViewAs(..) => Err(Error::permission_denied("access.view_as_limit")),
        Actor::Visitor(_) => Err(Error::permission_denied("access.denied")),
    }
}

impl Reports {
    /// Asks for a report in a file; needs `reports.export` and the permission of the report in the place.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::read`], and `conflict` (`reports.exports_waiting`) while several of theirs are still being
    /// written.
    pub async fn request_export(
        &self,
        actor: &Actor,
        (scope, code): (ScopeId, &str),
        made: &ReportChoices,
    ) -> Result<Export> {
        let by = person(actor)?;
        let place = self.place(scope).await?;
        let declared = self.declared(code, place.kind())?;
        self.told_of(actor, declared.permission, &place, made.group)
            .await?;
        self.access.require(actor, EXPORT, scope).await?;
        let choices = checked(declared, made)?;
        let mut tx = self.db.begin().await?;
        let waiting: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where requested_by = $1 and state = 'pending' and schedule_id is null",
            self.table("export")
        )))
        .bind(by.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if waiting >= WAITING {
            return Err(Error::conflict("reports.exports_waiting").with_param("most", WAITING.to_string()));
        }
        let row = sqlx::query(sql(format!(
            "insert into {} (id, scope_id, report, requested_by, choices) values ($1, $2, $3, $4, $5) returning {COLUMNS}",
            self.table("export")
        )))
        .bind(ExportId::generate().as_uuid())
        .bind(scope.as_uuid())
        .bind(declared.code)
        .bind(by.as_uuid())
        .bind(json!(choices))
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        kampus_tasks::Tasks::new(self.db.clone())
            .enqueue_in(&mut tx, EXPORT_JOB, &json!({}), None)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(export(&row))
    }

    /// The files the actor asked for in a place, the latest first, of the reports they may still read.
    ///
    /// # Errors
    ///
    /// Those of [`Reports::offered`].
    pub async fn exports(&self, actor: &Actor, scope: ScopeId) -> Result<Vec<Export>> {
        let offered = self.offered(actor, scope).await?;
        if !offered.exports {
            return Ok(Vec::new());
        }
        let codes: Vec<&str> = offered.reports.iter().map(|report| report.code).collect();
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where requested_by = $1 and scope_id = $2 and report = any($3)
             order by created_at desc, id desc limit 50",
            self.table("export")
        )))
        .bind(person(actor)?.as_uuid())
        .bind(scope.as_uuid())
        .bind(&codes)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows.iter().map(export).collect())
    }

    /// Writes the files that wait, at most a batch, and returns how many it wrote. One that cannot be written says why
    /// and does not stop the others.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn run_exports(&self, services: &ServiceContext) -> Result<u64> {
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS}, scope_id, requested_by from {} where state = 'pending' order by created_at limit $1",
            self.table("export")
        )))
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let files = services.service::<Files>()?;
        for row in &rows {
            let asked = export(row);
            let by = PrincipalId::from_uuid(row.get("requested_by"));
            let written = self
                .write(by, ScopeId::from_uuid(row.get("scope_id")), &asked, services)
                .await;
            let (file, count, error) = match written {
                Ok((file, count)) => (Some(file), i32::try_from(count).ok(), None),
                Err(error) => (None, None, Some(error.code().to_owned())),
            };
            let kept = sqlx::query(sql(format!(
                "update {} set state = $2, file_id = $3, rows = $4, error = $5, completed_at = now(), expires_at = $6
                 where id = $1 and state = 'pending'",
                self.table("export")
            )))
            .bind(asked.id.as_uuid())
            .bind(if file.is_some() { "completed" } else { "failed" })
            .bind(file.map(|file| file.as_uuid()))
            .bind(count)
            .bind(error)
            .bind(time::OffsetDateTime::now_utc() + EXPORT_LIFETIME)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?
            .rows_affected();
            match (kept, file, row.get::<Option<Uuid>, _>("schedule_id")) {
                (0, Some(file), _) => {
                    files.remove(file).await.ok();
                }
                (1, Some(_), Some(schedule)) => {
                    let whose = (asked.id, ScheduleId::from_uuid(schedule), by);
                    let place = ScopeId::from_uuid(row.get("scope_id"));
                    self.tell_sent(whose, (place, &asked.report), services).await?;
                }
                _ => {}
            }
        }
        Ok(u64::try_from(rows.len()).unwrap_or(u64::MAX))
    }

    /// Writes a file with every page of its report as the person may read it now; gives it with how many rows it has.
    async fn write(
        &self,
        by: PrincipalId,
        scope: ScopeId,
        asked: &Export,
        services: &ServiceContext,
    ) -> Result<(FileId, usize)> {
        let actor = Actor::Principal(by);
        let place = self.place(scope).await?;
        let declared = self.declared(&asked.report, place.kind())?;
        self.access.require(&actor, EXPORT, scope).await?;
        let choices = checked(declared, &asked.choices)?;
        let language = self.language_of(by, place.campus).await?;
        let zone = time_zone(&self.settings, place.campus).await?;
        let sheet = Sheet::new(declared, &self.strings, (&language, &zone));
        let mut text = sheet.titles();
        let mut count = 0;
        let mut after: Option<String> = None;
        loop {
            let page = PageRequest::new(Some(kampus_common::page::MAX_LIMIT), after.as_deref())?;
            let read = self
                .read_in(&actor, (&place, declared), &choices, &page, services)
                .await?;
            count += read.rows.len();
            if count > MOST_ROWS {
                return Err(Error::new(ErrorKind::TooLarge, "reports.file_too_long")
                    .with_param("most", MOST_ROWS.to_string()));
            }
            text.extend(read.rows.iter().map(|row| sheet.line(row)));
            match read.next {
                Some(next) => after = Some(next.encode()),
                None => break,
            }
        }
        let file = services
            .service::<Files>()?
            .store_for(
                EXPORT_AREA,
                scope,
                by,
                &format!("{}.csv", sheet.name()),
                (bytes::Bytes::from(text), "text/csv"),
            )
            .await?;
        Ok((file.id, count))
    }

    /// The language a person reads: the one they chose, or that of their campus.
    pub(super) async fn language_of(&self, person: PrincipalId, campus: ScopeId) -> Result<String> {
        if let Some(language) = self.users.language_of(person).await? {
            return Ok(language);
        }
        let found = self.settings.resolve(DEFAULT_LANGUAGE, campus).await?;
        Ok(found.value.as_str().unwrap_or("en").to_owned())
    }

    /// Removes the files whose week ended, with what was asked; returns how many.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn expire_exports(&self, services: &ServiceContext) -> Result<u64> {
        let due: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(sql(format!(
            "select id, file_id from {} where state <> 'pending' and expires_at < now()",
            self.table("export")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let files = services.service::<Files>()?;
        for file in due.iter().filter_map(|(_, file)| *file) {
            files.remove(FileId::from_uuid(file)).await.ok();
        }
        sqlx::query(sql(format!(
            "delete from {} where id = any($1)",
            self.table("export")
        )))
        .bind(due.iter().map(|(id, _)| *id).collect::<Vec<_>>())
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)
        .map(|gone| gone.rows_affected())
    }

    /// Whether a person may read a file: they asked for it, may still take the report to a file and it is still within
    /// its week.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn export_readable(&self, file: Uuid, principal: Option<Uuid>) -> Result<bool> {
        let Some(principal) = principal else {
            return Ok(false);
        };
        let found = sqlx::query(sql(format!(
            "select {COLUMNS}, scope_id from {} where file_id = $1 and requested_by = $2 and expires_at > now()",
            self.table("export")
        )))
        .bind(file)
        .bind(principal)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = found else {
            return Ok(false);
        };
        let actor = Actor::Principal(PrincipalId::from_uuid(principal));
        let scope = ScopeId::from_uuid(row.get("scope_id"));
        let report: String = row.get("report");
        match self.offered(&actor, scope).await {
            Ok(offered) => {
                Ok(offered.exports && offered.reports.iter().any(|offered| offered.code == report))
            }
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }
}
