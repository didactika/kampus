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
//! Announcing a message: a job tells every member of the conversation at once, each on the channels they receive
//! messages through, so sending costs the same however many are in it and nobody is left out when it fails midway.

use std::collections::BTreeMap;

use kampus_access::{PrincipalId, ScopeId};
use kampus_common::Result;
use kampus_common::text::{plain_of_rich, preview};
use serde_json::{Value, json};
use sqlx::Row;

use super::inbox::DELIVER_JOB;
use super::preference::{CampusSetting, reaches};
use crate::settings::notifications::MESSAGE_RECEIVED;
use crate::{EMAIL, INBOX, MessageId, NotificationId, Notify, PUSH, sql};

/// The job that tells the members of a conversation about a new message.
pub const ANNOUNCE_JOB: &str = "notify.announce_message";

/// The characters of a message its notification shows.
const PREVIEW: usize = 140;

/// A person to notify, whether in their inbox, and the other channels.
type Reached = (PrincipalId, bool, Vec<&'static str>);

impl Notify {
    /// Notifies the members of the conversation of a message, but its author and those who muted it, once each
    /// however many times it runs; returns how many it notified. A message that is gone notifies nobody.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; the job tries again then.
    pub async fn announce_message(&self, id: MessageId) -> Result<u64> {
        let Some(row) = sqlx::query(sql(format!(
            "select m.conversation_id, m.author_id, m.body, c.campus_id,
                 coalesce((select array_agg(mb.account_id order by mb.account_id) from {} mb
                     where mb.conversation_id = c.id and mb.left_at is null and not mb.muted
                       and mb.account_id <> m.author_id), '{{}}') as members
             from {} m join {} c on c.id = m.conversation_id where m.id = $1",
            self.table("member"),
            self.table("message"),
            self.table("conversation")
        )))
        .bind(id.as_uuid())
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?
        else {
            return Ok(0);
        };
        let payload = json!({
            "conversation": row.get::<uuid::Uuid, _>("conversation_id"),
            "message": id.as_uuid(),
            "author": row.get::<uuid::Uuid, _>("author_id"),
            "preview": preview(&plain_of_rich(row.get("body")), PREVIEW),
        });
        let campus = ScopeId::from_uuid(row.get("campus_id"));
        let reached = self
            .reached(
                MESSAGE_RECEIVED,
                campus,
                &row.get::<Vec<uuid::Uuid>, _>("members"),
            )
            .await?;
        self.notify_all(MESSAGE_RECEIVED, &reached, &payload, &id.as_uuid().to_string())
            .await
    }

    /// Notifies many people of a campus of the same thing, each on the channels they receive that type through, in a few
    /// statements however many they are. `dedupe` names what caused it, as in [`Notify::notify`], so a job that runs again
    /// tells only those who were left. Returns how many it notified; a type nobody declares notifies nobody.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn notify_people(
        &self,
        type_code: &str,
        (campus, people): (ScopeId, &[PrincipalId]),
        payload: &Value,
        dedupe: &str,
    ) -> Result<u64> {
        let people: Vec<uuid::Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        let reached = self.reached(type_code, campus, &people).await?;
        self.notify_all(type_code, &reached, payload, dedupe).await
    }

    /// The people of a campus a type reaches on some channel, with the channels; those it does not are left out.
    async fn reached(&self, type_code: &str, campus: ScopeId, people: &[uuid::Uuid]) -> Result<Vec<Reached>> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let Some(declared) = sqlx::query(sql(format!(
            "select channels, required from {} where code = $1 and retired_at is null",
            self.table("notification_type")
        )))
        .bind(type_code)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        else {
            return Ok(Vec::new());
        };
        let (required, channels): (bool, Value) = (declared.get("required"), declared.get("channels"));
        let given: BTreeMap<String, CampusSetting> = sqlx::query(sql(format!(
            "select channel, enabled, locked from {} where campus_id = $1 and type_code = $2",
            self.table("campus_default")
        )))
        .bind(campus.as_uuid())
        .bind(type_code)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| (r.get("channel"), (r.get("enabled"), r.get("locked"))))
        .collect();
        let chosen: BTreeMap<(uuid::Uuid, String), bool> = sqlx::query(sql(format!(
            "select account_id, channel, enabled from {} where type_code = $1 and account_id = any($2)",
            self.table("preference")
        )))
        .bind(type_code)
        .bind(people)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .iter()
        .map(|r| ((r.get("account_id"), r.get("channel")), r.get("enabled")))
        .collect();
        let on = |person: uuid::Uuid, channel: &str| {
            reaches(
                channel,
                (required, &channels),
                given.get(channel).copied(),
                chosen.get(&(person, channel.to_owned())).copied(),
            )
        };
        Ok(people
            .iter()
            .map(|person| {
                let sent = [EMAIL, PUSH].into_iter().filter(|c| on(*person, c)).collect();
                (PrincipalId::from_uuid(*person), on(*person, INBOX), sent)
            })
            .filter(|(_, inbox, sent): &Reached| *inbox || !sent.is_empty())
            .collect())
    }

    /// Creates the notification of every person at once with its deliveries, those already notified of the same cause
    /// left out; returns how many it created.
    async fn notify_all(
        &self,
        type_code: &str,
        people: &[Reached],
        payload: &Value,
        dedupe: &str,
    ) -> Result<u64> {
        if people.is_empty() {
            return Ok(0);
        }
        let channels: BTreeMap<uuid::Uuid, &[&str]> = people
            .iter()
            .map(|(p, _, sent)| (p.as_uuid(), &sent[..]))
            .collect();
        let mut tx = self.db.begin().await?;
        let created = sqlx::query(sql(format!(
            "insert into {} (id, type_code, recipient_id, dedupe, payload, in_inbox)
             select u.id, $1, u.recipient, $2, $3, u.inbox
             from unnest($4::uuid[], $5::uuid[], $6::boolean[]) as u(id, recipient, inbox)
             on conflict (recipient_id, type_code, dedupe) do nothing returning id, recipient_id",
            self.table("notification")
        )))
        .bind(type_code)
        .bind(dedupe)
        .bind(payload)
        .bind(people.iter().map(|_| uuid::Uuid::now_v7()).collect::<Vec<_>>())
        .bind(people.iter().map(|(p, ..)| p.as_uuid()).collect::<Vec<_>>())
        .bind(people.iter().map(|(_, inbox, _)| *inbox).collect::<Vec<_>>())
        .fetch_all(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let deliveries: Vec<(uuid::Uuid, String)> = created
            .iter()
            .flat_map(|r| {
                let sent = channels.get(&r.get::<uuid::Uuid, _>("recipient_id")).copied();
                sent.unwrap_or_default()
                    .iter()
                    .map(|c| (r.get("id"), (*c).to_owned()))
            })
            .collect();
        if !deliveries.is_empty() {
            let (ids, on): (Vec<uuid::Uuid>, Vec<String>) = deliveries.into_iter().unzip();
            sqlx::query(sql(format!(
                "insert into {} (notification_id, channel) select * from unnest($1::uuid[], $2::text[])",
                self.table("delivery")
            )))
            .bind(&ids)
            .bind(&on)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            kampus_tasks::Tasks::new(self.db.clone())
                .enqueue_in(&mut tx, DELIVER_JOB, &json!({}), None)
                .await?;
        }
        for row in &created {
            self.tell_delivered_in(
                &mut tx,
                NotificationId::from_uuid(row.get("id")),
                type_code,
                PrincipalId::from_uuid(row.get("recipient_id")),
            )
            .await?;
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(u64::try_from(created.len()).unwrap_or(u64::MAX))
    }
}
