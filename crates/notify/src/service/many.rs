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

//! Writing the same to many people at once, each in the conversation they have with whoever writes: nobody is told who
//! else it went to, and whoever may not be written to is left out. It is bounded, so nobody fills the inboxes of a
//! campus.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId, ScopeId};
use kampus_common::{Error, ErrorKind, FieldError, Result};
use kampus_identity::AccountId;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::announce::ANNOUNCE_JOB;
use super::conversation::{direct_key, not_allowed};
use super::people::COMPANIONS;
use crate::permissions::{MESSAGE_ANYONE, MESSAGE_MANY};
use crate::{ConversationId, MessageId, Notify, sql};

/// The most people one message goes to.
pub const MOST_PEOPLE: usize = 500;

/// The most messages to many people somebody sends within an hour, each person counted.
pub const MOST_IN_AN_HOUR: usize = 1_000;

/// What became of a message to many people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "WrittenToMany")]
pub struct Written {
    /// How many it was sent to.
    pub sent: usize,
    /// How many were left out, because the rules of messages do not let whoever writes reach them.
    pub left_out: usize,
}

impl Notify {
    /// Sends a message to many people, each in their own conversation with the actor, who needs `notify.message.many`
    /// in the scope it is about. The rules of messages decide whom it reaches, as they do one by one: people of the
    /// campus who may sign in, whom the actor may write to and with no block between them; the rest are counted, not
    /// named.
    ///
    /// # Errors
    ///
    /// `permission_denied` without the permission, for a token, for a visitor and for whoever sees the place as another role;
    /// `validation` (`notify.message_invalid`) for a text that is empty or too long and (`notify.too_many_people`) for
    /// more than [`MOST_PEOPLE`]; `rate_limited` (`notify.too_many_messages`) past [`MOST_IN_AN_HOUR`].
    pub async fn write_to_each(
        &self,
        actor: &Actor,
        scope: ScopeId,
        people: &[PrincipalId],
        body: &str,
    ) -> Result<Written> {
        kampus_access::person_only()?;
        let me = match actor {
            Actor::Principal(me) => *me,
            Actor::ViewAs(..) => return Err(Error::permission_denied("access.view_as_limit")),
            Actor::Visitor(_) => return Err(Error::permission_denied("access.denied")),
        };
        self.access().require(actor, MESSAGE_MANY, scope).await?;
        let people: BTreeSet<PrincipalId> = people.iter().copied().filter(|p| *p != me).collect();
        if people.len() > MOST_PEOPLE {
            return Err(Error::validation(
                "notify.too_many_people",
                vec![FieldError::new("people", "max_items")],
            )
            .with_param("most", MOST_PEOPLE.to_string()));
        }
        let body = super::message::checked(body, false)?;
        let campus = self.campus_of(me).await?.ok_or_else(not_allowed)?;
        let reached = self.reached_by(actor, (campus, me), &people).await?;
        if !reached.is_empty() {
            self.write_apart(campus, me, &reached, &body).await?;
        }
        Ok(Written {
            sent: reached.len(),
            left_out: people.len() - reached.len(),
        })
    }

    /// Those among some people the actor may write to, by the rule of the campus and the blocks.
    async fn reached_by(
        &self,
        actor: &Actor,
        (campus, me): (ScopeId, PrincipalId),
        people: &BTreeSet<PrincipalId>,
    ) -> Result<Vec<PrincipalId>> {
        let anyone = self.access().check(actor, MESSAGE_ANYONE, campus).await?.allowed;
        let within: Vec<AccountId> = match (anyone, self.messaging(campus).await?.as_str()) {
            (true, _) | (false, "campus") => {
                people.iter().map(|p| AccountId::from_uuid(p.as_uuid())).collect()
            }
            (false, "course") => {
                let companions = self.courses()?.companions_of(me, COMPANIONS).await?;
                let shared = companions.into_iter().filter(|p| people.contains(p));
                shared.map(|p| AccountId::from_uuid(p.as_uuid())).collect()
            }
            _ => return Ok(Vec::new()),
        };
        let most = u32::try_from(MOST_PEOPLE).unwrap_or(u32::MAX);
        let active = self
            .identity()?
            .active_people(campus, None, &within, Some(&within), most)
            .await?;
        let blocked = self.blocked_with(me).await?;
        Ok(active
            .into_iter()
            .map(|account| PrincipalId::from_uuid(account.as_uuid()))
            .filter(|person| !blocked.contains(person))
            .collect())
    }

    /// Writes a message in the direct conversation with each of some people, opening those there are not, and leaves a
    /// job for each that tells them; in a few statements however many they are.
    async fn write_apart(
        &self,
        campus: ScopeId,
        me: PrincipalId,
        people: &[PrincipalId],
        body: &str,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        // One at a time for each person, so what they send at once is counted.
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("notify.many:{}", me.as_uuid()))
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        let lately: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} where author_id = $1 and sent_at > now() - interval '1 hour'",
            self.table("message")
        )))
        .bind(me.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if usize::try_from(lately)
            .unwrap_or(usize::MAX)
            .saturating_add(people.len())
            > MOST_IN_AN_HOUR
        {
            return Err(Error::new(ErrorKind::RateLimited, "notify.too_many_messages")
                .with_param("most", MOST_IN_AN_HOUR.to_string()));
        }
        let keys: Vec<String> = people.iter().map(|person| direct_key(me, *person)).collect();
        let accounts: Vec<Uuid> = people.iter().map(PrincipalId::as_uuid).collect();
        sqlx::query(sql(format!(
            "insert into {} (id, campus_id, kind, direct_key, created_by)
             select id, $3, 'direct', key, $4 from unnest($1::uuid[], $2::text[]) as new(id, key)
             on conflict (direct_key) do nothing",
            self.table("conversation")
        )))
        .bind(
            people
                .iter()
                .map(|_| ConversationId::generate().as_uuid())
                .collect::<Vec<_>>(),
        )
        .bind(&keys)
        .bind(campus.as_uuid())
        .bind(me.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "insert into {} (conversation_id, account_id)
             select c.id, who.id from unnest($1::text[], $2::uuid[]) as of(key, person)
             join {} c on c.direct_key = of.key cross join lateral (values (of.person), ($3)) as who(id)
             on conflict do nothing",
            self.table("member"),
            self.table("conversation")
        )))
        .bind(&keys)
        .bind(&accounts)
        .bind(me.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let messages: Vec<Uuid> = keys.iter().map(|_| MessageId::generate().as_uuid()).collect();
        sqlx::query(sql(format!(
            "with sent as (insert into {message} (id, conversation_id, author_id, body)
                 select new.id, c.id, $3, $4 from unnest($1::uuid[], $2::text[]) as new(id, key)
                 join {conversation} c on c.direct_key = new.key returning conversation_id, sent_at)
             update {member} m set last_read_at = sent.sent_at from sent
             where m.conversation_id = sent.conversation_id and m.account_id = $3",
            message = self.table("message"),
            conversation = self.table("conversation"),
            member = self.table("member")
        )))
        .bind(&messages)
        .bind(&keys)
        .bind(me.as_uuid())
        .bind(body)
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        let told: Vec<_> = messages.iter().map(|id| json!({ "message": id })).collect();
        kampus_tasks::Tasks::new(self.db.clone())
            .enqueue_each_in(&mut tx, ANNOUNCE_JOB, &told)
            .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }
}
