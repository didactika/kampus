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
//! from the texts of the module of the type, or from the summary of the type; a failed delivery is tried again later, and given up after its attempts or
//! when the transport refuses it for good.

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::{ErrorKind, Result};
use kampus_module::ServiceContext;
use serde_json::Value;
use sqlx::Row;

use kampus_push::Device;

use crate::ports::transport::Envelope;
use crate::{EMAIL, Notify, sql};

/// How many deliveries one run sends.
const BATCH: i64 = 100;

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

    /// Sends the deliveries whose time came, at most a batch per run, and returns how many it tried. Each one
    /// is taken by one run only.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn deliver(&self, services: &ServiceContext) -> Result<u64> {
        let rows = sqlx::query(sql(format!(
            "update {d} set attempts = attempts + 1, next_attempt_at = now() + interval '10 minutes'
             from (select notification_id, channel from {d} where state = 'pending' and next_attempt_at <= now()
                   order by next_attempt_at limit $1 for update skip locked) due
             where {d}.notification_id = due.notification_id and {d}.channel = due.channel
             returning {d}.notification_id, {d}.channel, {d}.attempts",
            d = self.table("delivery")
        )))
        .bind(BATCH)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        for row in &rows {
            let notification: uuid::Uuid = row.get("notification_id");
            let channel: String = row.get("channel");
            let attempts: i32 = row.get("attempts");
            let outcome = self.send_one(notification, &channel, services).await;
            let (state, error, retry_minutes) = match &outcome {
                Ok(()) => ("sent", None, 0),
                Err(e)
                    if e.code() == "notify.no_address"
                        || e.kind() == ErrorKind::Validation
                        || attempts >= MAX_ATTEMPTS =>
                {
                    ("dead", Some(e.code().to_owned()), 0)
                }
                Err(e) => (
                    "pending",
                    Some(e.code().to_owned()),
                    5 * 2_i32.pow(u32::try_from(attempts).unwrap_or(0)),
                ),
            };
            sqlx::query(sql(format!(
                "update {} set state = $3, last_error = $4,
                     sent_at = case when $3 = 'sent' then now() else sent_at end,
                     next_attempt_at = now() + make_interval(mins => $5)
                 where notification_id = $1 and channel = $2",
                self.table("delivery")
            )))
            .bind(notification)
            .bind(&channel)
            .bind(state)
            .bind(error)
            .bind(retry_minutes)
            .execute(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(u64::try_from(rows.len()).unwrap_or(0))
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
            return Err(kampus_common::Error::conflict("notify.no_address"));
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
            body: render(&body, &summary, &payload),
            devices,
        };
        let transport = if channel == EMAIL { &self.email } else { &self.push };
        let sent = transport.send(&envelope).await?;
        if !sent.gone.is_empty() {
            self.forget_devices(account, &sent.gone).await?;
            if sent.gone.len() == envelope.to.len() {
                return Err(kampus_common::Error::conflict("notify.no_address"));
            }
        }
        Ok(())
    }
}
