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

//! The messages of a discussion, a page at a time in the order they are read: each answer followed by those that hang from
//! it, the oldest first. A page may start at the first one that was not read, or at one somebody was sent to.

use std::collections::HashMap;

use kampus_access::Actor;
use kampus_common::{Cursor, Error, FieldError, Result, Timestamp};
use kampus_module::ServiceContext;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::here::Here;
use super::list::{Kept, READ_BY, named};
use super::{no_message, sql};
use crate::{Forums, Message, MessageFile, Messages};

/// Where a page of a discussion starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// At the first message the caller has not read; at the start when it is on the first page, or there is none.
    Unread,
    /// At a message; at the start when it is on the first page.
    Message(Uuid),
}

/// Which page of a discussion is asked for: with nothing, the first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Turn {
    /// The one after a position.
    pub after: Option<Cursor>,
    /// The one before a position.
    pub before: Option<Cursor>,
    /// The one where something is.
    pub at: Option<At>,
}

/// The place of a message in the order they are read: the answer it hangs from, and its own number.
type Place = (i32, i32);

/// Before every message.
const START: Place = (0, 0);

/// The cursor of a message: which one it is, and not its place, whose holes would tell that there are others.
fn cursor(row: &PgRow) -> Cursor {
    Cursor::from_bytes(row.get::<Uuid, _>("id").as_bytes().to_vec())
}

/// The columns of a message, `m`, with who wrote the one it answers, `p`, and whether it has answers.
const COLUMNS: &str =
    "m.id, m.number, m.thread, m.parent_id, m.account_id, m.body, m.created_at, m.edited_at, m.deleted_at,
    m.private, m.to_account_id, m.version, m.edited_by, p.number as parent_number,
    p.account_id as parent_account, h.id as head_id";

/// Messages of `{t}`, with the ones [`COLUMNS`] needs besides: the one each answers and the one it hangs from.
fn table(name: &str) -> String {
    format!(
        "{name} m left join {name} p on p.id = m.parent_id
         left join {name} h on h.discussion_id = m.discussion_id and h.number = m.thread and h.number <> m.number"
    )
}

/// Which messages of a discussion are read, after the first: those of nobody else while theirs is waited for. `$1` is the
/// discussion, `$2` the person, `$3` whether they read private answers and `$4` whether the others wait. The place of a
/// deleted one is there for an answer they read, as an empty one would tell of an answer to somebody else.
fn within(table: &str) -> String {
    let answers = READ_BY.replace("m.", "c.");
    format!(
        "m.discussion_id = $1 and (m.number > 1 or $5) and {READ_BY} and (not $4 or m.account_id = $2)
         and (m.deleted_at is null or exists (select 1 from {table} c where c.parent_id = m.id and {answers}))"
    )
}

impl Forums {
    /// The place of a message a page starts after or ends before.
    async fn place_in(
        &self,
        conn: &mut PgConnection,
        of: &Kept,
        (cursor, field): (&Cursor, &str),
    ) -> Result<Place> {
        let wrong = || Error::validation("common.page_invalid", vec![FieldError::new(field, "cursor")]);
        let id = Uuid::from_slice(cursor.as_bytes()).map_err(|_| wrong())?;
        let row = sqlx::query(sql(format!(
            "select thread, number from {} where id = $1 and discussion_id = $2",
            self.table("message")
        )))
        .bind(id)
        .bind(of.id)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(wrong)?;
        Ok((row.get("thread"), row.get("number")))
    }

    /// How many answers somebody reads before a place, but those that were deleted; up to some when they are only
    /// wanted to know whether a page is the first.
    async fn before_in(
        &self,
        conn: &mut PgConnection,
        (here, of): (&Here, &Kept),
        (place, most): (Place, Option<i64>),
    ) -> Result<i64> {
        sqlx::query_scalar(sql(format!(
            "select count(*) from (select 1 from {} m where {} and (m.thread, m.number) < ($6, $7)
                 and ($8::bigint is not null or m.deleted_at is null) limit $8) as few",
            self.table("message"),
            within(&self.table("message"))
        )))
        .bind(of.id)
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(of.waits)
        .bind(of.placed.main)
        .bind(place.0)
        .bind(place.1)
        .bind(most)
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// The first place of a page that is asked by what is in it.
    async fn starts_at(
        &self,
        conn: &mut PgConnection,
        (here, of): (&Here, &Kept),
        at: At,
        limit: i64,
    ) -> Result<Place> {
        let message = self.table("message");
        let (which, id) = match at {
            At::Unread => (
                "m.number > $6 and m.deleted_at is null and m.account_id is distinct from $2 and $7::uuid is null",
                None,
            ),
            At::Message(id) => ("$6 >= 0 and m.id = $7", Some(id)),
        };
        let row = sqlx::query(sql(format!(
            "select m.thread, m.number from {message} m where {} and {which} order by m.thread, m.number limit 1",
            within(&self.table("message"))
        )))
        .bind(of.id)
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(of.waits)
        .bind(of.placed.main)
        .bind(of.read)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let Some(row) = row else {
            return Ok(START);
        };
        let found: Place = (row.get("thread"), row.get("number"));
        let before = self.before_in(conn, (here, of), (found, Some(limit))).await?;
        Ok(if before < limit {
            START
        } else {
            (found.0, found.1 - 1)
        })
    }

    /// The first message of a discussion, which starts it; none in a forum that is one discussion.
    pub(super) async fn first_in(&self, conn: &mut PgConnection, of: &Kept) -> Result<Option<PgRow>> {
        if of.placed.main {
            return Ok(None);
        }
        sqlx::query(sql(format!(
            "select {COLUMNS}, exists (select 1 from {t} c where c.parent_id = m.id) as answered
             from {} where m.discussion_id = $1 and m.number = 1",
            table(&self.table("message")),
            t = self.table("message")
        )))
        .bind(of.id)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// A page of the messages of a discussion, with the discussion.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` (`activity_forum.discussion_not_found`) for one they do not read; and
    /// `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn messages(
        &self,
        actor: &Actor,
        discussion: Uuid,
        (turn, limit): (&Turn, u32),
        services: &ServiceContext,
    ) -> Result<Messages> {
        let module = self.module_of(discussion).await?;
        let here = self.here(actor, module, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let of = self.discussion_in(&mut conn, &here, discussion).await?;
        let limit = i64::from(limit);
        let backwards = turn.before.is_some();
        let from = match (&turn.before, &turn.after, turn.at) {
            (Some(before), ..) => self.place_in(&mut conn, &of, (before, "before")).await?,
            (None, Some(after), _) => self.place_in(&mut conn, &of, (after, "after")).await?,
            (None, None, Some(at)) => self.starts_at(&mut conn, (&here, &of), at, limit).await?,
            (None, None, None) => START,
        };
        let (than, order) = if backwards { ("<", "desc") } else { (">", "asc") };
        let mut rows = sqlx::query(sql(format!(
            "select {COLUMNS}, exists (select 1 from {t} c where c.parent_id = m.id) as answered
             from {} where {} and (m.thread, m.number) {than} ($6, $7)
             order by m.thread {order}, m.number {order} limit $8",
            table(&self.table("message")),
            within(&self.table("message")),
            t = self.table("message"),
        )))
        .bind(of.id)
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(of.waits)
        .bind(of.placed.main)
        .bind(from.0)
        .bind(from.1)
        .bind(limit + 1)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let more = rows.len() > usize::try_from(limit).unwrap_or(usize::MAX);
        rows.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        if backwards {
            rows.reverse();
        }
        let earlier = if backwards {
            more
        } else {
            from > START && !rows.is_empty()
        };
        let later = if backwards { !rows.is_empty() } else { more };
        let previous = rows.first().filter(|_| earlier).map(cursor);
        let next = rows.last().filter(|_| later).map(cursor);
        let before = match rows.first() {
            Some(row) if earlier => {
                let place = (row.get("thread"), row.get("number"));
                self.before_in(&mut conn, (&here, &of), (place, None)).await?
            }
            _ => 0,
        };
        let first = self.first_in(&mut conn, &of).await?;
        let has_first = first.is_some();
        rows.splice(0..0, first);
        let files = self.files_of_in(&mut conn, &rows).await?;
        drop(conn);
        let mut items = self.as_messages((&here, &of), (&rows, files)).await?;
        let first = has_first.then(|| items.remove(0));
        let discussion = self
            .told(&here, vec![of])
            .await?
            .pop()
            .ok_or_else(super::no_discussion)?;
        Ok(Messages {
            discussion,
            first,
            items,
            before,
            previous,
            next,
        })
    }

    /// A message as somebody reads it, after a change of theirs.
    pub(super) async fn message_of(&self, here: &Here, discussion: Uuid, id: Uuid) -> Result<Message> {
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let of = self.discussion_in(&mut conn, here, discussion).await?;
        let row = sqlx::query(sql(format!(
            "select {COLUMNS}, exists (select 1 from {t} c where c.parent_id = m.id) as answered
             from {} where m.id = $1",
            table(&self.table("message")),
            t = self.table("message")
        )))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(no_message)?;
        let rows = std::slice::from_ref(&row);
        let files = self.files_of_in(&mut conn, rows).await?;
        drop(conn);
        self.as_messages((here, &of), (rows, files))
            .await?
            .pop()
            .ok_or_else(no_message)
    }

    /// The files of some rows.
    async fn files_of_in(
        &self,
        conn: &mut PgConnection,
        rows: &[PgRow],
    ) -> Result<HashMap<Uuid, Vec<MessageFile>>> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.get("id")).collect();
        self.files_among_in(conn, &ids).await
    }

    /// Rows as messages, with their files, the names of whoever they name and what the caller may do with each. It asks
    /// other modules, so whoever calls it holds no connection meanwhile.
    async fn as_messages(
        &self,
        (here, of): (&Here, &Kept),
        (rows, mut files): (&[PgRow], HashMap<Uuid, Vec<MessageFile>>),
    ) -> Result<Vec<Message>> {
        let people: Vec<Uuid> = rows
            .iter()
            .flat_map(|row| {
                ["account_id", "to_account_id", "parent_account", "edited_by"]
                    .into_iter()
                    .filter_map(|column| row.get::<Option<Uuid>, _>(column))
            })
            .collect();
        let names = self.names(people).await?;
        let writes = here.may_answer(&of.placed).is_ok();
        Ok(rows
            .iter()
            .map(|row| message(row, (here, of, writes), &names, &mut files))
            .collect())
    }
}

/// A message from its row.
fn message(
    row: &PgRow,
    (here, of, writes): (&Here, &Kept, bool),
    names: &HashMap<Uuid, String>,
    files: &mut HashMap<Uuid, Vec<MessageFile>>,
) -> Message {
    let instant = |column: &str| {
        row.get::<Option<time::OffsetDateTime>, _>(column)
            .map(Timestamp::from_offset_date_time)
    };
    let whom = |column: &str| {
        row.get::<Option<Uuid>, _>(column)
            .map(|person| named(names, person))
    };
    let (id, number, thread): (Uuid, i32, i32) = (row.get("id"), row.get("number"), row.get("thread"));
    let created_at = Timestamp::from_offset_date_time(row.get("created_at"));
    let author: Option<Uuid> = row.get("account_id");
    let deleted = instant("deleted_at").is_some();
    let mine = here.me.is_some() && author == here.my_id();
    let changes = !deleted && mine && writes && here.rules.still_editable(created_at, here.now);
    let first = number == 1 && !of.placed.main;
    let answered: bool = row.get("answered");
    let deeper = row
        .get::<Option<i32>, _>("parent_number")
        .is_some_and(|parent| parent != thread && (parent != 1 || of.placed.main));
    Message {
        id,
        under: row.get("head_id"),
        parent: row.get("parent_id"),
        answers_to: whom("parent_account").filter(|_| deeper),
        author: whom("account_id"),
        mine,
        body: row.get("body"),
        files: files.remove(&id).unwrap_or_default(),
        created_at,
        edited_at: instant("edited_at"),
        edited_by: whom("edited_by").filter(|by| Some(by.id) != author),
        deleted,
        private: row.get("private"),
        private_to: whom("to_account_id"),
        unread: here.me.is_some() && !mine && !deleted && number > of.read,
        may_edit: changes || (here.rights.manage && !deleted),
        may_delete: (here.rights.manage && (first || !deleted)) || (changes && !answered),
        version: row.get("version"),
    }
}
