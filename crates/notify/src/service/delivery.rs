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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Deliveries: one per notification and channel that is not the inbox, sent by a job after the change that
//! caused it is committed. The text comes from the template of the campus of the person in their language,
//! from the texts of the module of the type, or from the summary of the type. A failed delivery is tried again later,
//! and given up after its attempts or when the transport refuses it for good; a failure of the configuration or of the
//! whole channel is no attempt, so nothing is lost while an operator puts it right.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{Error, ErrorKind, Result};
use kampus_module::ServiceContext;
use serde_json::{Value, json};
use sqlx::Row;

use kampus_push::Device;

use crate::ports::transport::Envelope;
use crate::{EMAIL, Notify, PUSH, events, sql};

/// How many deliveries are taken at a time: few, so the ones taken are sent well within their lease.
const BATCH: i64 = 10;

/// The error of a delivery without any address or device to go to.
const NO_ADDRESS: &str = "notify.no_address";

/// The minutes until a delivery refused for the configuration of its channel is tried again.
const MISCONFIGURED_WAIT: i32 = 30;

/// The hours after which a push notification nobody could send is old news and is given up.
const PUSH_HOURS: i32 = 24;

/// How many times a delivery is tried before it is given up.
pub const MAX_ATTEMPTS: i32 = 5;

/// The language of a template when the person chose none, or none was written in theirs.
pub const DEFAULT_LOCALE: &str = "en";

/// Fills the placeholders of a template (`{{name}}`) with the fields of the payload and the summary of the
/// type; a placeholder without a value is left empty.
#[must_use]
pub fn render(template: &str, summary: &str, payload: &Value) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let key = after[..end].trim();
        let value = if key == "summary" {
            summary.to_owned()
        } else {
            match payload.get(key) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            }
        };
        out.push_str(&value);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// What becomes of a delivery once it was tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// It was sent.
    Sent,
    /// It is given up.
    Dead,
    /// It is tried again after some minutes; whether this try counts as an attempt.
    Later(i32, bool),
    /// Its channel sends nothing now: it waits for it, and this try does not count.
    Waits,
}

/// What becomes of a delivery after its attempt of a number.
fn fate(outcome: &Result<()>, attempts: i32) -> Fate {
    match outcome {
        Ok(()) => Fate::Sent,
        Err(e) if e.code() == kampus_mail::UNUSABLE => Fate::Waits,
        Err(e) if matches!(e.code(), kampus_mail::MISCONFIGURED | kampus_push::MISCONFIGURED) => {
            Fate::Later(MISCONFIGURED_WAIT, false)
        }
        Err(e) if e.code() == NO_ADDRESS || e.kind() == ErrorKind::Validation || attempts >= MAX_ATTEMPTS => {
            Fate::Dead
        }
        Err(_) => Fate::Later(5 * 2_i32.pow(u32::try_from(attempts).unwrap_or(0)), true),
    }
}

/// A delivery taken by a run.
struct Taken {
    /// Its notification.
    notification: uuid::Uuid,
    /// Its channel.
    channel: String,
}

impl Notify {
    /// The language a person reads: the one they chose, or that of their campus.
    async fn language_for(
        &self,
        account: PrincipalId,
        campus: Option<ScopeId>,
        services: &ServiceContext,
    ) -> Result<String> {
        if let Ok(users) = services.service::<kampus_users::Users>()
            && let Some(language) = users
                .language_of(kampus_identity::AccountId::from_uuid(account.as_uuid()))
                .await?
        {
            return Ok(language);
        }
        Ok(match &self.letterhead {
            Some(letterhead) => letterhead.language(campus.map(|c| c.as_uuid())).await,
            None => DEFAULT_LOCALE.to_owned(),
        })
    }

    /// The subject and body of a type for a channel in a language, before its placeholders are filled: those the
    /// campus wrote, those the module brings, or the summary of the type.
    pub(crate) async fn words(
        &self,
        campus: Option<ScopeId>,
        type_code: &str,
        channel: &str,
        language: &str,
        summary: &str,
    ) -> Result<(String, String)> {
        let row = sqlx::query(sql(format!(
            "select subject, body from {} where campus_id = $1 and type_code = $2 and channel = $3
                 and locale in ($4, $5) order by (locale = $4) desc limit 1",
            self.table("template")
        )))
        .bind(campus.map(|c| c.as_uuid()))
        .bind(type_code)
        .bind(channel)
        .bind(language)
        .bind(DEFAULT_LOCALE)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        if let Some(r) = row {
            return Ok((r.get("subject"), r.get("body")));
        }
        let subject = self
            .strings
            .text(language, &format!("{type_code}.notification"))
            .unwrap_or(summary)
            .to_owned();
        let body = if channel == EMAIL {
            self.strings
                .text(language, &format!("{type_code}.mail"))
                .unwrap_or(summary)
                .to_owned()
        } else {
            subject.clone()
        };
        Ok((subject, body))
    }

    /// Where a notification goes on a channel: the email of the person, or the endpoints of their devices
    /// with the devices themselves.
    async fn addresses(
        &self,
        account: PrincipalId,
        channel: &str,
        services: &ServiceContext,
    ) -> Result<(Vec<String>, Vec<Device>)> {
        if channel == EMAIL {
            let identity = services.service::<kampus_identity::Identity>()?;
            let email = identity
                .email_of(kampus_identity::AccountId::from_uuid(account.as_uuid()))
                .await?;
            return Ok((email.into_iter().collect(), Vec::new()));
        }
        let devices: Vec<Device> = sqlx::query(sql(format!(
            "select endpoint, p256dh, auth from {} where account_id = $1 order by created_at",
            self.table("push_subscription")
        )))
        .bind(account.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| Device {
            endpoint: r.get("endpoint"),
            p256dh: r.get("p256dh"),
            auth: r.get("auth"),
        })
        .collect();
        Ok((devices.iter().map(|d| d.endpoint.clone()).collect(), devices))
    }

    /// Removes the push subscriptions of an account that their push service says are gone.
    async fn forget_devices(&self, account: PrincipalId, gone: &[String]) -> Result<()> {
        sqlx::query(sql(format!(
            "delete from {} where account_id = $1 and endpoint = any($2)",
            self.table("push_subscription")
        )))
        .bind(account.as_uuid())
        .bind(gone)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(())
    }

    /// Sends the deliveries whose time came, a few at a time, until none is left or the time given ends; returns how
    /// many it tried. A channel that sends nothing now is left alone for the rest of the run.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn deliver_due(&self, services: &ServiceContext, within: Duration) -> Result<u64> {
        let started = Instant::now();
        let (mut waiting, mut tried) = (BTreeSet::new(), 0);
        loop {
            let batch = self.deliver_batch(services, &mut waiting).await?;
            tried += batch;
            if batch == 0 || started.elapsed() >= within {
                return Ok(tried);
            }
        }
    }

    /// Sends a few of the deliveries whose time came, and returns how many it tried. Each one is taken by one run only.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn deliver(&self, services: &ServiceContext) -> Result<u64> {
        self.deliver_batch(services, &mut BTreeSet::new()).await
    }

    /// Takes a few deliveries due of the channels that send now and tries each, adding to `waiting` the channels found
    /// to send nothing.
    async fn deliver_batch(&self, services: &ServiceContext, waiting: &mut BTreeSet<String>) -> Result<u64> {
        let skipped: Vec<String> = waiting.iter().cloned().collect();
        // Those taken are leased, and another run takes them again only when this one stopped before trying them.
        let taken: Vec<Taken> = sqlx::query(sql(format!(
            "update {d} set next_attempt_at = now() + interval '10 minutes'
             from (select notification_id, channel from {d} where state = 'pending' and next_attempt_at <= now()
                       and not (channel = any($2))
                   order by next_attempt_at limit $1 for update skip locked) due
             where {d}.notification_id = due.notification_id and {d}.channel = due.channel
             returning {d}.notification_id, {d}.channel",
            d = self.table("delivery")
        )))
        .bind(BATCH)
        .bind(&skipped)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| Taken {
            notification: r.get("notification_id"),
            channel: r.get("channel"),
        })
        .collect();
        let mut tried = 0;
        for delivery in &taken {
            if waiting.contains(&delivery.channel) {
                self.settle(delivery, Fate::Waits, None, false).await?;
                continue;
            }
            // Counted before it is sent, so one that stops the process does not come back for ever.
            let attempts: i32 = sqlx::query_scalar(sql(format!(
                "update {} set attempts = attempts + 1 where notification_id = $1 and channel = $2 returning attempts",
                self.table("delivery")
            )))
            .bind(delivery.notification)
            .bind(&delivery.channel)
            .fetch_one(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            tried += 1;
            let outcome = self
                .send_one(delivery.notification, &delivery.channel, services)
                .await;
            let fate = fate(&outcome, attempts);
            if fate == Fate::Waits {
                tracing::error!(channel = %delivery.channel, error = ?outcome, "a channel sends nothing now; its deliveries wait");
                waiting.insert(delivery.channel.clone());
            } else if matches!(fate, Fate::Later(_, false)) {
                tracing::error!(channel = %delivery.channel, error = ?outcome, "a channel refuses the configuration of the installation");
            }
            self.settle(delivery, fate, outcome.err().as_ref(), true).await?;
        }
        Ok(tried)
    }

    /// Records what became of a delivery, and publishes that one was given up when it had somewhere to go. `counted`
    /// tells whether its attempt was counted already.
    async fn settle(&self, delivery: &Taken, fate: Fate, error: Option<&Error>, counted: bool) -> Result<()> {
        let (state, minutes, uncount) = match fate {
            Fate::Sent => ("sent", 0, false),
            Fate::Dead => ("dead", 0, false),
            Fate::Later(minutes, counts) => ("pending", minutes, counted && !counts),
            Fate::Waits => ("pending", 1, counted),
        };
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(sql(format!(
            "update {d} d set state = case when $3 = 'pending' and d.channel = '{PUSH}'
                     and n.created_at < now() - make_interval(hours => $7) then 'dead' else $3 end,
                 last_error = coalesce($4, d.last_error), attempts = greatest(d.attempts - $6, 0),
                 sent_at = case when $3 = 'sent' then now() else d.sent_at end,
                 next_attempt_at = now() + make_interval(mins => $5)
             from {n} n where n.id = d.notification_id and d.notification_id = $1 and d.channel = $2
             returning d.state, n.type_code, n.recipient_id",
            d = self.table("delivery"),
            n = self.table("notification")
        )))
        .bind(delivery.notification)
        .bind(&delivery.channel)
        .bind(state)
        .bind(error.map(Error::code))
        .bind(minutes)
        .bind(i32::from(uncount))
        .bind(PUSH_HOURS)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if let Some(row) = row
            && row.get::<String, _>("state") == "dead"
            && let Some(error) = error.filter(|e| e.code() != NO_ADDRESS)
        {
            let mut event = kampus_events::Publish::new(
                events::DELIVERY_DEAD,
                Some(delivery.notification),
                json!({
                    "notification": delivery.notification,
                    "type": row.get::<String, _>("type_code"),
                    "recipient": row.get::<uuid::Uuid, _>("recipient_id"),
                    "channel": delivery.channel,
                    "error": error.code(),
                }),
            );
            event.summary = Some(format!(
                "{} by {}: {}",
                events::DELIVERY_DEAD,
                delivery.channel,
                error.code()
            ));
            kampus_events::Events::new(self.db.clone())
                .publish_in(&mut tx, event)
                .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Renders and sends one delivery.
    async fn send_one(
        &self,
        notification: uuid::Uuid,
        channel: &str,
        services: &ServiceContext,
    ) -> Result<()> {
        let row = sqlx::query(sql(format!(
            "select n.recipient_id, n.type_code, n.payload, t.summary from {} n join {} t on t.code = n.type_code
             where n.id = $1",
            self.table("notification"),
            self.table("notification_type")
        )))
        .bind(notification)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let account = PrincipalId::from_uuid(row.get("recipient_id"));
        let type_code: String = row.get("type_code");
        let payload: Value = row.get("payload");
        let summary: String = row.get("summary");
        let (to, devices) = self.addresses(account, channel, services).await?;
        if to.is_empty() {
            return Err(Error::conflict(NO_ADDRESS));
        }
        let campus = self.campus_of(account).await?;
        let language = self.language_for(account, campus, services).await?;
        let (subject, body) = self
            .words(campus, &type_code, channel, &language, &summary)
            .await?;
        let envelope = Envelope {
            channel: channel.to_owned(),
            account: account.as_uuid(),
            campus: campus.map(|c| c.as_uuid()),
            language,
            to,
            subject: render(&subject, &summary, &payload),
            body: render(&body, &summary, &payload).trim_end().to_owned(),
            devices,
        };
        let transport = if channel == EMAIL { &self.email } else { &self.push };
        let sent = transport.send(&envelope).await?;
        if !sent.gone.is_empty() {
            self.forget_devices(account, &sent.gone).await?;
            if sent.gone.len() == envelope.to.len() {
                return Err(Error::conflict(NO_ADDRESS));
            }
        }
        Ok(())
    }
}
