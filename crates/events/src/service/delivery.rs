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

//! Delivery: the dispatch turns each committed event into one delivery per listener of its type, and
//! deliveries run after commit, at least once, in order for each object and listener, with retries and
//! back-off; a delivery that runs out of attempts is dead, visible and replayable.

use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_module::Event;
use kampus_module::http::Authority;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgConnection, Row};

use crate::permissions::DELIVERY_MANAGE;
use crate::{Events, sql};

/// How many times a delivery runs before it is dead.
pub const MAX_ATTEMPTS: i32 = 8;

/// The longest wait between two attempts, in seconds.
const LONGEST_WAIT: f64 = 3600.0;

/// How long one run of a listener may take, in seconds.
pub const TIMEOUT_SECONDS: u32 = 60;

/// How long a runner holds a delivery, in seconds: longer than a run may take, so that a run that ends at its limit
/// still records how, and no one else takes the delivery of a process that is alive.
const LEASE_SECONDS: u32 = TIMEOUT_SECONDS + 30;

/// A delivery a runner claimed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Claimed {
    /// The listener.
    pub(crate) listener: uuid::Uuid,
    /// Its module.
    pub(crate) module: String,
    /// Its name.
    pub(crate) name: String,
    /// The event.
    pub(crate) event: Event,
    /// This attempt's number, from 1.
    pub(crate) attempt: i32,
}

/// How a run of a delivery ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    /// The listener did its work.
    Done,
    /// What the event is about was deleted since, as the listener answered: nothing is left to do.
    Obsolete(String),
    /// The listener failed with this error.
    Failed(String),
    /// The process stopped before the listener ended; the run does not count.
    Interrupted,
}

/// How a delivery goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryState {
    /// Waiting for its turn, or for its next attempt.
    Pending,
    /// The listener did its work.
    Done,
    /// It ran out of attempts.
    Dead,
}

impl DeliveryState {
    /// The state as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Dead => "dead",
        }
    }

    /// Reads a state.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        [Self::Pending, Self::Done, Self::Dead]
            .into_iter()
            .find(|state| state.as_str() == text)
    }
}

/// A delivery as operators see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Delivery {
    /// The listener, which names the delivery with its event.
    pub listener_id: uuid::Uuid,
    /// The module of the listener.
    pub module: String,
    /// The name of the listener.
    pub listener: String,
    /// The event.
    pub event: uuid::Uuid,
    /// The type of the event.
    pub code: String,
    /// When the event happened.
    pub occurred_at: Timestamp,
    /// How it goes.
    pub state: DeliveryState,
    /// Whether it waits for its listener, which is turned off or whose module is not installed any more.
    pub paused: bool,
    /// How many times it ran.
    pub attempts: i32,
    /// The error of its last attempt; of a `done` one, why there was nothing left to do.
    pub last_error: Option<String>,
}

/// The place in the list of deliveries a cursor names: the instant and the event, and the listener.
fn place(cursor: &Cursor) -> Result<(Timestamp, uuid::Uuid, uuid::Uuid)> {
    let wrong = || Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]);
    let (event, listener) = cursor.as_bytes().split_at_checked(32).ok_or_else(wrong)?;
    let (at, event) = Cursor::from_bytes(event.to_vec()).instant()?;
    Ok((at, event, uuid::Uuid::from_slice(listener).map_err(|_| wrong())?))
}

impl Events {
    /// Turns the committed events of the outbox into deliveries for every listener of their type or of
    /// `events.any`, and marks them dispatched; returns how many events it dispatched. While another process
    /// dispatches the first events that wait, this one waits for it: were it to go on with the later ones, their
    /// deliveries could run before those of an earlier event of the same object are there to hold them.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn dispatch(&self) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select event_id from {} where dispatched_at is null order by created_at, event_id limit 200
             for update",
            self.table("outbox")
        )))
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if ids.is_empty() {
            return Ok(0);
        }
        sqlx::query(sql(format!(
            "insert into {deliveries} (listener_id, event_id, object, occurred_at)
             select l.id, e.id, e.object, e.occurred_at from {events} e
             join {listeners} l on l.type_code in (e.type_code, 'events.any') and l.retired_at is null
             where e.id = any($1) on conflict do nothing",
            deliveries = self.table("delivery"),
            events = self.table("event"),
            listeners = self.table("listener")
        )))
        .bind(&ids)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let dispatched = sqlx::query(sql(format!(
            "update {} set dispatched_at = now() where event_id = any($1)",
            self.table("outbox")
        )))
        .bind(&ids)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(dispatched)
    }

    /// Claims the next delivery this process can run: due, of an enabled listener it has, not leased, and
    /// with no earlier delivery to the same listener about the same object still waiting.
    pub(crate) async fn claim(&self, listeners: &[uuid::Uuid]) -> Result<Option<Claimed>> {
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(sql(format!(
            "update {deliveries} d set attempts = d.attempts + 1,
                 lease_until = now() + make_interval(secs => {LEASE_SECONDS})
             where (d.listener_id, d.event_id) = (
                 select q.listener_id, q.event_id from {deliveries} q
                 join {listeners} l on l.id = q.listener_id and l.enabled
                 where q.state = 'pending' and q.next_attempt_at <= now() and q.listener_id = any($1)
                 and (q.lease_until is null or q.lease_until < now())
                 and not exists (
                     select 1 from {deliveries} p where p.listener_id = q.listener_id and p.state = 'pending'
                     and p.object = q.object and (p.occurred_at, p.event_id) < (q.occurred_at, q.event_id))
                 order by q.next_attempt_at, q.occurred_at limit 1 for update of q skip locked)
             returning d.listener_id, d.event_id, d.attempts",
            deliveries = self.table("delivery"),
            listeners = self.table("listener")
        )))
        .bind(listeners)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(None);
        };
        let listener: uuid::Uuid = row.get("listener_id");
        let event_id: uuid::Uuid = row.get("event_id");
        let detail = sqlx::query(sql(format!(
            "select l.module, l.name, e.type_code, e.type_version, e.scope, e.actor, e.object, e.payload,
             e.occurred_at, e.depth from {} e, {} l where e.id = $1 and l.id = $2",
            self.table("event"),
            self.table("listener")
        )))
        .bind(event_id)
        .bind(listener)
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(Some(Claimed {
            listener,
            module: detail.get("module"),
            name: detail.get("name"),
            event: Event {
                id: event_id,
                code: detail.get("type_code"),
                version: u16::try_from(detail.get::<i32, _>("type_version")).unwrap_or(1),
                scope: detail.get("scope"),
                actor: detail.get("actor"),
                object: detail.get("object"),
                payload: detail.get("payload"),
                occurred_at: Timestamp::from_offset_date_time(detail.get("occurred_at")),
                depth: u8::try_from(detail.get::<i32, _>("depth")).unwrap_or(u8::MAX),
            },
            attempt: row.get("attempts"),
        }))
    }

    /// Records how a run of a delivery ended: done, retried after a wait that doubles, or dead after its last
    /// attempt. A run whose lease expired, so that the delivery was taken again, changes nothing.
    pub(crate) async fn finish(&self, delivery: &Claimed, ended: &Ended) -> Result<()> {
        let dead = delivery.attempt >= MAX_ATTEMPTS;
        let (change, error) = match ended {
            Ended::Done => ("state = 'done', done_at = now(), last_error = $4", None),
            Ended::Obsolete(answer) => ("state = 'done', done_at = now(), last_error = $4", Some(answer)),
            Ended::Failed(error) if dead => ("state = 'dead', last_error = $4", Some(error)),
            Ended::Failed(error) => (
                "last_error = $4, next_attempt_at = now() + make_interval(secs => $5::double precision)",
                Some(error),
            ),
            Ended::Interrupted => (
                "attempts = attempts - 1, last_error = coalesce($4, last_error)",
                None,
            ),
        };
        let wait = 2_f64.powi(delivery.attempt).min(LONGEST_WAIT);
        let recorded = sqlx::query(sql(format!(
            "update {} set {change}, lease_until = null
             where listener_id = $1 and event_id = $2 and attempts = $3 and state = 'pending'",
            self.table("delivery")
        )))
        .bind(delivery.listener)
        .bind(delivery.event.id)
        .bind(delivery.attempt)
        .bind(error)
        .bind(wait)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        let (module, listener, event) = (&delivery.module, &delivery.name, delivery.event.id);
        if recorded == 0 {
            tracing::warn!(module, listener, %event, "a delivery was taken again before its run ended");
        } else if let (Ended::Failed(error), true) = (ended, dead) {
            tracing::error!(module, listener, %event, error, "a delivery is dead after its last attempt");
        }
        Ok(())
    }

    /// The deliveries in a state, the newest event first.
    ///
    /// # Errors
    ///
    /// `validation` for a cursor that is not one, `unavailable` when the database fails.
    pub async fn deliveries(&self, state: DeliveryState, page: &PageRequest) -> Result<Page<Delivery>> {
        let after = page.after().map(place).transpose()?;
        let rows = sqlx::query(sql(format!(
            "select d.listener_id, l.module, l.name, d.event_id, e.type_code, d.occurred_at, d.attempts, d.last_error,
               not l.enabled or l.retired_at is not null as paused
             from {} d join {} l on l.id = d.listener_id join {} e on e.id = d.event_id
             where d.state = $1
               and ($2::timestamptz is null or (d.occurred_at, d.event_id, d.listener_id) < ($2, $3, $4))
             order by d.occurred_at desc, d.event_id desc, d.listener_id desc limit $5",
            self.table("delivery"),
            self.table("listener"),
            self.table("event")
        )))
        .bind(state.as_str())
        .bind(after.map(|(at, ..)| at.as_offset_date_time()))
        .bind(after.map(|(_, event, _)| event))
        .bind(after.map(|(.., listener)| listener))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let at = |r: &sqlx::postgres::PgRow| Timestamp::from_offset_date_time(r.get("occurred_at"));
        Page::read(
            &rows,
            page.limit(),
            |r| {
                let mut bytes = Cursor::at_instant(at(r), r.get("event_id")).as_bytes().to_vec();
                bytes.extend_from_slice(r.get::<uuid::Uuid, _>("listener_id").as_bytes());
                Cursor::from_bytes(bytes)
            },
            |r| {
                Ok(Delivery {
                    listener_id: r.get("listener_id"),
                    module: r.get("module"),
                    listener: r.get("name"),
                    event: r.get("event_id"),
                    code: r.get("type_code"),
                    occurred_at: at(r),
                    state,
                    paused: r.get("paused"),
                    attempts: r.get("attempts"),
                    last_error: r.get("last_error"),
                })
            },
        )
    }

    /// Runs the dead deliveries again, all of them or those of one event; returns how many.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn replay(&self, event: Option<uuid::Uuid>) -> Result<u64> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        self.replay_in(&mut conn, None, event).await
    }

    /// Runs again, for an operator, the dead delivery of an event to a listener, or every dead one; tells who did it, and
    /// returns how many. One whose listener is turned off waits until it is on.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `events.delivery.manage` in every campus, `not_found`
    /// (`events.delivery_not_found`) for a delivery there is not, `conflict` (`events.delivery_not_dead`) for one that did
    /// not fail.
    pub async fn retry_for(
        &self,
        operator: &dyn Authority,
        one: Option<(uuid::Uuid, uuid::Uuid)>,
    ) -> Result<u64> {
        operator.require_everywhere(DELIVERY_MANAGE).await?;
        let (listener, event) = one.unzip();
        let mut tx = self.db.begin().await?;
        let retried = self.replay_in(&mut tx, listener, event).await?;
        if retried == 0 {
            if one.is_none() {
                return Ok(0);
            }
            let known: bool = sqlx::query_scalar(sql(format!(
                "select exists (select 1 from {} where listener_id = $1 and event_id = $2)",
                self.table("delivery")
            )))
            .bind(listener)
            .bind(event)
            .fetch_one(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            return Err(if known {
                Error::conflict("events.delivery_not_dead")
            } else {
                Error::not_found("events.delivery_not_found")
            });
        }
        operator
            .tell_in(
                &mut tx,
                crate::events::DELIVERIES_RETRIED,
                event,
                json!({ "listener": listener, "event": event, "deliveries": retried }),
            )
            .await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(retried)
    }

    /// Queues dead deliveries again: those of a listener, of an event, of both, or every one.
    async fn replay_in(
        &self,
        conn: &mut PgConnection,
        listener: Option<uuid::Uuid>,
        event: Option<uuid::Uuid>,
    ) -> Result<u64> {
        sqlx::query(sql(format!(
            "update {} set state = 'pending', attempts = 0, next_attempt_at = now(), last_error = null
             where state = 'dead' and ($1::uuid is null or event_id = $1) and ($2::uuid is null or listener_id = $2)",
            self.table("delivery")
        )))
        .bind(event)
        .bind(listener)
        .execute(conn)
        .await
        .map(|r| r.rows_affected())
        .map_err(kampus_db::classify)
    }

    /// Turns a listener on or off; while off, its deliveries wait, and are not lost.
    ///
    /// # Errors
    ///
    /// `not_found` for an unknown listener.
    pub async fn set_listener(&self, module: &str, name: &str, enabled: bool) -> Result<()> {
        let changed = sqlx::query(sql(format!(
            "update {} set enabled = $3 where module = $1 and name = $2",
            self.table("listener")
        )))
        .bind(module)
        .bind(name)
        .bind(enabled)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .rows_affected();
        if changed == 0 {
            return Err(Error::not_found("events.listener_not_found"));
        }
        Ok(())
    }
}
