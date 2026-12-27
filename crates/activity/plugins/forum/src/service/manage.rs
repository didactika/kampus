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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Keeping a forum in order: a message is deleted, and leaves its place when it has answers; a discussion goes with the
//! message that starts it, is put before the others, and is closed or opened again.

use kampus_access::{Actor, PrincipalId};
use kampus_common::{Error, Result};
use kampus_events::Publish;
use kampus_module::ServiceContext;
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::here::Here;
use super::write::may_change;
use super::{author, denied, no_discussion, sql};
use crate::events::{DELETED, DISCUSSION_CHANGED, DISCUSSION_DELETED};
use crate::{Discussion, Forums};

impl Forums {
    /// Deletes a message. One with answers leaves its place, without its text; the one that starts a discussion takes all
    /// of it. Its author does it while nobody answered and for as long as the forum says; whoever has
    /// `activity_forum.message.manage`, at any time.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` for a message they do not read; `permission_denied` for one of somebody
    /// else; and `conflict` (`activity_forum.too_late`) after that time, or (`activity_forum.answered`) for one with
    /// answers.
    pub async fn delete(&self, actor: &Actor, message: Uuid, services: &ServiceContext) -> Result<()> {
        let (here, of) = self.readable(actor, message, services).await?;
        let me = author(actor)?;
        let mut tx = self.db.begin().await?;
        let row = self.held_in(&mut tx, message).await?;
        let starts = row.get::<i32, _>("number") == 1 && !of.placed.main;
        let answered: bool = row.get("answered");
        if !(starts && here.rights.manage) {
            may_change(&here, &of, &row)?;
        }
        if answered && !here.rights.manage {
            return Err(Error::conflict("activity_forum.answered"));
        }
        if starts {
            self.delete_discussion_in(&mut tx, &here, of.id).await?;
            return tx.commit().await.map_err(kampus_db::classify);
        }
        self.keep_files_in(&mut tx, (message, &here), &[], me).await?;
        self.take_away_in(&mut tx, message, answered).await?;
        self.count_again_in(&mut tx, of.id, row.get("private")).await?;
        let whose: Option<Uuid> = row.get("account_id");
        if let Some(whose) = whose {
            self.takes_part_in(&mut tx, (here.module(), PrincipalId::from_uuid(whose)), (0, -1))
                .await?;
        }
        self.tell_in(&mut tx, DELETED, &here, (of.id, message, whose))
            .await?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Takes a message away: its text, also as it was before, when it has answers, or its row, with those above it that were deleted and only had
    /// it.
    pub(super) async fn take_away_in(
        &self,
        conn: &mut PgConnection,
        message: Uuid,
        answered: bool,
    ) -> Result<()> {
        let table = self.table("message");
        if answered {
            sqlx::query(sql(format!(
                "delete from {} where message_id = $1",
                self.table("message_version")
            )))
            .bind(message)
            .execute(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
            return sqlx::query(sql(format!(
                "update {table} set body = '', words = '', deleted_at = now(), version = version + 1 where id = $1"
            )))
            .bind(message)
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify);
        }
        let mut gone = Some(message);
        while let Some(id) = gone {
            let above: Option<Uuid> = sqlx::query_scalar(sql(format!(
                "delete from {table} where id = $1 returning parent_id"
            )))
            .bind(id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(kampus_db::classify)?
            .flatten();
            gone = sqlx::query_scalar(sql(format!(
                "select m.id from {table} m where m.id = $1 and m.deleted_at is not null and m.parent_id is not null
                     and not exists (select 1 from {table} c where c.parent_id = m.id)"
            )))
            .bind(above)
            .fetch_optional(&mut *conn)
            .await
            .map_err(kampus_db::classify)?;
        }
        Ok(())
    }

    /// Counts the messages of a discussion that lost one, and finds which is the last.
    pub(super) async fn count_again_in(
        &self,
        conn: &mut PgConnection,
        discussion: Uuid,
        private: bool,
    ) -> Result<()> {
        if private {
            return sqlx::query(sql(format!(
                "update {} set private_messages = greatest(private_messages - 1, 0) where id = $1",
                self.table("discussion")
            )))
            .bind(discussion)
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify);
        }
        sqlx::query(sql(format!(
            "update {d} d set messages = greatest(d.messages - 1, 0), last_at = coalesce(l.created_at, d.created_at),
                 last_by = l.account_id
             from (select 1) as one left join lateral (
                 select m.created_at, m.account_id from {m} m
                 where m.discussion_id = $1 and m.deleted_at is null and not m.private order by m.number desc limit 1
             ) l on true where d.id = $1",
            d = self.table("discussion"),
            m = self.table("message")
        )))
        .bind(discussion)
        .execute(conn)
        .await
        .map(drop)
        .map_err(kampus_db::classify)
    }

    /// Deletes a discussion with its messages, whose files go with them.
    async fn delete_discussion_in(&self, conn: &mut PgConnection, here: &Here, id: Uuid) -> Result<()> {
        let rows = sqlx::query(sql(format!(
            "select account_id, count(*) filter (where number = 1)::int as started,
                 count(*) filter (where number > 1)::int as answered
             from {} where discussion_id = $1 and account_id is not null and deleted_at is null group by account_id
             order by account_id",
            self.table("message")
        )))
        .bind(id)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let whose: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "delete from {} where id = $1 returning account_id",
            self.table("discussion")
        )))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(no_discussion)?;
        for row in &rows {
            let account = PrincipalId::from_uuid(row.get("account_id"));
            let less = (-row.get::<i32, _>("started"), -row.get::<i32, _>("answered"));
            self.takes_part_in(conn, (here.module(), account), less).await?;
        }
        let payload = json!({
            "module": here.module(),
            "course": here.opened.course,
            "discussion": id,
            "account": whose,
        });
        self.publish_in(conn, here, Publish::new(DISCUSSION_DELETED, Some(id), payload))
            .await
    }

    /// Puts a discussion before the others or back among them, and closes it or opens it again: what is left out stays as
    /// it is. Needs `activity_forum.discussion.pin` and `activity_forum.discussion.close`. One that closed by itself is
    /// opened by writing in it.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` for a discussion they do not read; `permission_denied`; and `conflict`
    /// (`activity_forum.one_discussion`) for the one of a forum that is one, which has no others.
    pub async fn arrange(
        &self,
        actor: &Actor,
        discussion: Uuid,
        (pinned, closed): (Option<bool>, Option<bool>),
        services: &ServiceContext,
    ) -> Result<Discussion> {
        let id = self.module_of(discussion).await?;
        let here = self.here(actor, id, services).await?;
        let mut tx = self.db.begin().await?;
        let of = self.discussion_in(&mut tx, &here, discussion).await?;
        author(actor)?;
        if (pinned.is_some() && !here.rights.pin) || (closed.is_some() && !here.rights.close) {
            return Err(denied());
        }
        if of.placed.main && pinned.is_some() {
            return Err(Error::conflict("activity_forum.one_discussion"));
        }
        let changed = sqlx::query(sql(format!(
            "update {} set pinned = coalesce($2, pinned),
                 closed_at = case when $3 is null then closed_at when $3 then coalesce(closed_at, now()) end
             where id = $1 and (pinned is distinct from coalesce($2, pinned)
                 or (closed_at is not null) is distinct from coalesce($3, closed_at is not null))
             returning pinned, closed_at is not null as closed",
            self.table("discussion")
        )))
        .bind(discussion)
        .bind(pinned)
        .bind(closed)
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        if let Some(row) = changed {
            let payload = json!({
                "module": id,
                "course": here.opened.course,
                "discussion": discussion,
                "pinned": row.get::<bool, _>("pinned"),
                "closed": row.get::<bool, _>("closed"),
            });
            let event = Publish::new(DISCUSSION_CHANGED, Some(discussion), payload);
            self.publish_in(&mut tx, &here, event).await?;
        }
        let of = self.discussion_in(&mut tx, &here, discussion).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.told(&here, vec![of]).await?.pop().ok_or_else(no_discussion)
    }
}
