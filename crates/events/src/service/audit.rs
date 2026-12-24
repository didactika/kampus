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
// @package   kampus-events
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The audit log: append-only entries of the audited events, read by where they happened, by who did them or by what
//! they are about, and removed only by their retention.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::{Cursor, Page, PageRequest, Result, Timestamp};
use kampus_module::http::{Authority, Reach};
use serde::Serialize;
use serde_json::Value;
use sqlx::Row;

use crate::permissions::AUDIT_VIEW;
use crate::{Events, sql};

/// How many pages of entries nobody may see are read at most for one page of the log.
const MOST_READS: usize = 10;

/// How long events that no audit entry keeps are retained, in days.
const EVENT_RETENTION_DAYS: i32 = 90;

/// How long audit entries, and the events they keep, are retained, in days.
const AUDIT_RETENTION_DAYS: i32 = 730;

/// An entry of the audit log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct AuditEntry {
    /// The entry.
    pub id: uuid::Uuid,
    /// The event it records.
    pub event: uuid::Uuid,
    /// Its type.
    pub code: String,
    /// The scope it happened in.
    pub scope: Option<uuid::Uuid>,
    /// Who did it.
    pub actor: Option<uuid::Uuid>,
    /// What it was about.
    pub object: Option<uuid::Uuid>,
    /// The person it was about, when there is one.
    pub subject: Option<uuid::Uuid>,
    /// What else the event names, by the field of its type: the role that was given, the course, the record.
    pub involved: BTreeMap<String, uuid::Uuid>,
    /// What happened.
    pub summary: String,
    /// When.
    pub at: Timestamp,
}

/// What the log is asked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuditFilter {
    /// Who did it.
    pub actor: Option<uuid::Uuid>,
    /// What it was about.
    pub object: Option<uuid::Uuid>,
    /// Who did it or whom it was about.
    pub person: Option<uuid::Uuid>,
    /// The type of the event.
    pub code: Option<String>,
    /// Since when, included.
    pub from: Option<Timestamp>,
    /// Until when, left out.
    pub until: Option<Timestamp>,
}

/// A type of event the audit log keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct AuditedType {
    /// The type.
    pub code: String,
    /// The module that declares it.
    pub module: String,
    /// What happened, in English.
    pub summary: String,
}

/// What was purged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Purged {
    /// Audit entries past their retention.
    pub audit_entries: u64,
    /// Events past their retention, with their deliveries.
    pub events: u64,
}

/// The identifiers an event holds, by their field; its other values are left out, since they may tell more than the log.
fn involved(payload: &Value) -> BTreeMap<String, uuid::Uuid> {
    payload
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(field, value)| Some((field.clone(), value.as_str()?.parse().ok()?)))
        .collect()
}

impl Events {
    /// The entries that match a filter among what a reach holds, newest first. Who may read them is decided by the
    /// caller, as for the objects they are about.
    ///
    /// # Errors
    ///
    /// `validation` for a cursor that is not one, `unavailable` when the database fails.
    pub async fn audit(
        &self,
        reach: &Reach,
        filter: &AuditFilter,
        page: &PageRequest,
    ) -> Result<Page<AuditEntry>> {
        let after = page.after().map(Cursor::instant).transpose()?;
        let (campus, scopes) = match reach {
            Reach::Everything => (None, None),
            Reach::Campus(campus, scopes) => (Some(*campus), Some(scopes)),
            Reach::Scopes(scopes) => (None, Some(scopes)),
        };
        let rows = sqlx::query(sql(format!(
            "select a.id, a.event_id, e.type_code, a.scope, a.actor, a.object, a.subject, a.summary, a.at, e.payload
             from {} a join {} e on e.id = a.event_id
             where ($1::uuid[] is null or a.scope = any($1) or a.campus = $2)
               and ($3::uuid is null or a.actor = $3) and ($4::uuid is null or a.object = $4)
               and ($5::text is null or e.type_code = $5)
               and ($6::timestamptz is null or a.at >= $6) and ($7::timestamptz is null or a.at < $7)
               and ($8::timestamptz is null or (a.at, a.id) < ($8, $9))
               and ($11::uuid is null or a.actor = $11 or a.subject = $11 or a.object = $11)
             order by a.at desc, a.id desc limit $10",
            self.table("audit_entry"),
            self.table("event")
        )))
        .bind(scopes)
        .bind(campus)
        .bind(filter.actor)
        .bind(filter.object)
        .bind(filter.code.as_deref())
        .bind(filter.from.map(|t| t.as_offset_date_time()))
        .bind(filter.until.map(|t| t.as_offset_date_time()))
        .bind(after.map(|(at, _)| at.as_offset_date_time()))
        .bind(after.map(|(_, id)| id))
        .bind(i64::from(page.limit()) + 1)
        .bind(filter.person)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let at = |r: &sqlx::postgres::PgRow| Timestamp::from_offset_date_time(r.get("at"));
        Page::read(
            &rows,
            page.limit(),
            |r| Cursor::at_instant(at(r), r.get("id")),
            |r| {
                Ok(AuditEntry {
                    id: r.get("id"),
                    event: r.get("event_id"),
                    code: r.get("type_code"),
                    scope: r.get("scope"),
                    actor: r.get("actor"),
                    object: r.get("object"),
                    subject: r.get("subject"),
                    involved: involved(&r.get("payload")),
                    summary: r.get("summary"),
                    at: at(r),
                })
            },
        )
    }

    /// The entries of a scope and of the scopes below it that whoever asks may see, newest first; needs
    /// `events.audit.view` there, and what happened in a scope below where they do not hold it is left out. A page may
    /// hold fewer entries than asked for and still have a next one.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, `not_found` for an unknown scope, and those of [`Events::audit`].
    pub async fn audit_for(
        &self,
        reader: &dyn Authority,
        scope: uuid::Uuid,
        filter: &AuditFilter,
        page: &PageRequest,
    ) -> Result<Page<AuditEntry>> {
        reader.require(AUDIT_VIEW, scope).await?;
        let reach = reader.reach(scope).await?;
        let mut asked = page.clone();
        let mut reads = 0;
        loop {
            let mut found = self.audit(&reach, filter, &asked).await?;
            let scopes: BTreeSet<uuid::Uuid> = found.items.iter().filter_map(|e| e.scope).collect();
            let hidden = reader
                .hidden_among(AUDIT_VIEW, &scopes.into_iter().collect::<Vec<_>>())
                .await?;
            found
                .items
                .retain(|e| e.scope.is_none_or(|s| !hidden.contains(&s)));
            reads += 1;
            match &found.next {
                Some(next) if found.items.is_empty() && reads < MOST_READS => {
                    asked = PageRequest::new(Some(page.limit()), Some(&next.encode()))?;
                }
                _ => return Ok(found),
            }
        }
    }

    /// The types of events the audit log keeps, by module.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn audited_types(&self) -> Result<Vec<AuditedType>> {
        Ok(sqlx::query(sql(format!(
            "select code, module, summary from {} where audited and retired_at is null order by module, code",
            self.table("event_type")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| AuditedType {
            code: r.get("code"),
            module: r.get("module"),
            summary: r.get("summary"),
        })
        .collect())
    }

    /// Removes audit entries and events past their retention; events still waiting for a delivery stay, unless its
    /// listener is gone from the build.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn purge(&self) -> Result<Purged> {
        let mut tx = self.db.begin().await?;
        sqlx::query(sql("set local kampus.audit_retention = 'on'".to_owned()))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        let audit_entries = sqlx::query(sql(format!(
            "delete from {} where at < now() - make_interval(days => $1)",
            self.table("audit_entry")
        )))
        .bind(AUDIT_RETENTION_DAYS)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        let events = sqlx::query(sql(format!(
            "delete from {events} e where e.occurred_at < now() - make_interval(days => $1)
             and not exists (select 1 from {audit} a where a.event_id = e.id)
             and not exists (select 1 from {deliveries} d join {listeners} l on l.id = d.listener_id
                 where d.event_id = e.id and d.state = 'pending' and l.retired_at is null)
             and not exists (select 1 from {outbox} o where o.event_id = e.id and o.dispatched_at is null)",
            events = self.table("event"),
            audit = self.table("audit_entry"),
            deliveries = self.table("delivery"),
            listeners = self.table("listener"),
            outbox = self.table("outbox")
        )))
        .bind(EVENT_RETENTION_DAYS)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Purged {
            audit_entries,
            events,
        })
    }
}
