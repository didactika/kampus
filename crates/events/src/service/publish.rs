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

//! Publishing: an event is written with its outbox entry in the transaction of the change it reports, so
//! a change that rolls back publishes nothing; an audited event writes its audit entry in the same
//! transaction.

use std::collections::HashMap;

use kampus_common::{Error, FieldError, Result};
use kampus_module::Event;
use serde_json::Value;
use sqlx::{PgConnection, Row};

use crate::{Events, sql};

/// How long a chain of events published by listeners may grow.
pub const MAX_DEPTH: u8 = 10;

/// An event to publish.
#[derive(Debug, Clone, PartialEq)]
pub struct Publish<'a> {
    /// Its declared type.
    pub code: &'a str,
    /// The scope it happened in.
    pub scope: Option<uuid::Uuid>,
    /// The campus of that scope, for the audit log.
    pub campus: Option<uuid::Uuid>,
    /// Who made it happen.
    pub actor: Option<uuid::Uuid>,
    /// What it is about.
    pub object: Option<uuid::Uuid>,
    /// What happened: an object with every field its type declares.
    pub payload: Value,
    /// What the audit log says about it, for an audited type; its code when absent.
    pub summary: Option<String>,
    /// The event whose listener publishes this one, so the chain is measured.
    pub cause: Option<&'a Event>,
}

impl<'a> Publish<'a> {
    /// An event of a type about an object, with its payload.
    #[must_use]
    pub const fn new(code: &'a str, object: Option<uuid::Uuid>, payload: Value) -> Self {
        Self {
            code,
            scope: None,
            campus: None,
            actor: None,
            object,
            payload,
            summary: None,
            cause: None,
        }
    }
}

impl Events {
    /// Publishes an event inside the caller's transaction; listeners receive it after the transaction
    /// commits, and never if it rolls back. It happens when it is published, not when its transaction started, and
    /// always after the last event of its object, even when the clock of the database was set back since: of two
    /// changes of one object, where the second waits for the first, the events keep that order.
    ///
    /// # Errors
    ///
    /// `validation` (`events.type_unknown`) for an undeclared type or `events.any`, `validation` (`events.payload_invalid`)
    /// naming the declared fields the payload lacks, `conflict` (`events.chain_limit_reached`) when
    /// listeners published more than [`MAX_DEPTH`] events in a chain.
    pub async fn publish_in(&self, conn: &mut PgConnection, event: Publish<'_>) -> Result<uuid::Uuid> {
        self.publish_many_in(conn, vec![event])
            .await?
            .pop()
            .ok_or_else(|| Error::internal("events.not_published"))
    }

    /// Publishes several events inside the caller's transaction, in their order and in a number of queries that does
    /// not grow with how many there are, for a change that reaches many people; returns their identifiers.
    ///
    /// # Errors
    ///
    /// As [`Events::publish_in`]; one wrong event publishes none.
    pub async fn publish_many_in(
        &self,
        conn: &mut PgConnection,
        events: Vec<Publish<'_>>,
    ) -> Result<Vec<uuid::Uuid>> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let codes: Vec<&str> = events.iter().map(|e| e.code).collect();
        let declared: HashMap<String, Declared> = sqlx::query(sql(format!(
            "select code, version, fields, personal_fields, audited from {} where code = any($1) and retired_at is null",
            self.table("event_type")
        )))
        .bind(&codes)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|row| {
            let declared = Declared {
                version: row.get("version"),
                fields: serde_json::from_value(row.get::<Value, _>("fields")).unwrap_or_default(),
                personal: serde_json::from_value(row.get::<Value, _>("personal_fields")).unwrap_or_default(),
                audited: row.get("audited"),
            };
            (row.get("code"), declared)
        })
        .collect();
        let mut rows = Rows::default();
        let mut audited = Rows::default();
        for event in events {
            let of = declared.get(event.code).filter(|_| event.code != crate::ANY);
            let of = of.ok_or_else(|| {
                Error::validation("events.type_unknown", vec![FieldError::new("code", "declared")])
                    .with_param("code", event.code.to_owned())
            })?;
            let depth = checked(&event, &of.fields)?;
            rows.push(&event, of.version, depth);
            if of.audited {
                audited.events.extend(rows.ids.last());
                audited.push(&event, of.version, depth);
                audited.subjects.push(subject(&event.payload, &of.personal));
            }
        }
        let request = kampus_module::http::REQUEST_ID.try_with(Clone::clone).ok();
        sqlx::query(sql(format!(
            "with published as (
                 insert into {events}
                     (id, type_code, type_version, scope, actor, object, payload, depth, request, occurred_at)
                 select e.id, e.code, e.version, e.scope, e.actor, e.object, e.payload, e.depth, $9,
                     greatest((select clock_timestamp()), last.at) + e.n * interval '1 microsecond'
                 from unnest($1::uuid[], $2::text[], $3::int[], $4::uuid[], $5::uuid[], $6::uuid[], $7::jsonb[],
                         $8::int[]) with ordinality as e(id, code, version, scope, actor, object, payload, depth, n)
                 left join lateral (
                     select max(p.occurred_at) as at from {events} p where p.object = e.object) last on true
                 returning id, occurred_at
             ) insert into {} (event_id, created_at) select id, occurred_at from published",
            self.table("outbox"),
            events = self.table("event")
        )))
        .bind(&rows.ids)
        .bind(&rows.codes)
        .bind(&rows.versions)
        .bind(&rows.scopes)
        .bind(&rows.actors)
        .bind(&rows.objects)
        .bind(&rows.payloads)
        .bind(&rows.depths)
        .bind(request)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        if !audited.ids.is_empty() {
            sqlx::query(sql(format!(
                "insert into {} (id, event_id, campus, scope, actor, object, summary, subject)
                 select * from unnest($1::uuid[], $2::uuid[], $3::uuid[], $4::uuid[], $5::uuid[], $6::uuid[], $7::text[],
                     $8::uuid[])",
                self.table("audit_entry")
            )))
            .bind(&audited.ids)
            .bind(&audited.events)
            .bind(&audited.campuses)
            .bind(&audited.scopes)
            .bind(&audited.actors)
            .bind(&audited.objects)
            .bind(&audited.summaries)
            .bind(&audited.subjects)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(rows.ids)
    }
}

/// What the declaration of a type says to whoever publishes one of its events.
struct Declared {
    /// Its version.
    version: i32,
    /// The fields its payload has.
    fields: Vec<String>,
    /// Those of them that hold personal data, the person it is about first.
    personal: Vec<String>,
    /// Whether the audit log keeps it.
    audited: bool,
}

/// The columns of the rows some events become, one list per column.
#[derive(Default)]
struct Rows {
    /// The identifiers of the rows.
    ids: Vec<uuid::Uuid>,
    /// The events the rows are about, for the audit log.
    events: Vec<uuid::Uuid>,
    /// Their types.
    codes: Vec<String>,
    /// The versions of their types.
    versions: Vec<i32>,
    /// Their scopes.
    scopes: Vec<Option<uuid::Uuid>>,
    /// The campuses of their scopes.
    campuses: Vec<Option<uuid::Uuid>>,
    /// Who made them happen.
    actors: Vec<Option<uuid::Uuid>>,
    /// What they are about.
    objects: Vec<Option<uuid::Uuid>>,
    /// What happened.
    payloads: Vec<Value>,
    /// How far in a chain each is.
    depths: Vec<i32>,
    /// What the audit log says about each.
    summaries: Vec<String>,
    /// The people the entries of the audit log are about.
    subjects: Vec<Option<uuid::Uuid>>,
}

/// The person an event is about: the account in the first of the personal fields of its type that holds one.
fn subject(payload: &Value, personal: &[String]) -> Option<uuid::Uuid> {
    personal
        .iter()
        .find_map(|field| payload.get(field)?.as_str()?.parse().ok())
}

impl Rows {
    /// Adds the row of an event.
    fn push(&mut self, event: &Publish<'_>, version: i32, depth: u8) {
        self.ids.push(uuid::Uuid::now_v7());
        self.codes.push(event.code.to_owned());
        self.versions.push(version);
        self.scopes.push(event.scope);
        self.campuses.push(event.campus);
        self.actors.push(event.actor);
        self.objects.push(event.object);
        self.payloads.push(event.payload.clone());
        self.depths.push(i32::from(depth));
        self.summaries
            .push(event.summary.clone().unwrap_or_else(|| event.code.to_owned()));
    }
}

/// How far in a chain an event is, once its payload has the fields its type declares and the chain is not too long.
fn checked(event: &Publish<'_>, fields: &[String]) -> Result<u8> {
    let missing: Vec<FieldError> = fields
        .iter()
        .filter(|f| event.payload.get(f.as_str()).is_none())
        .map(|f| FieldError::new(format!("payload.{f}"), "required"))
        .collect();
    if !event.payload.is_object() || !missing.is_empty() {
        return Err(
            Error::validation("events.payload_invalid", missing).with_param("code", event.code.to_owned())
        );
    }
    let depth = event.cause.map_or(0, |c| c.depth.saturating_add(1));
    if depth > MAX_DEPTH {
        tracing::error!(
            code = event.code,
            depth,
            "a chain of events reached its limit and stopped"
        );
        return Err(Error::conflict("events.chain_limit_reached").with_param("code", event.code.to_owned()));
    }
    Ok(depth)
}
