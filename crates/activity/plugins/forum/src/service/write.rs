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

//! Writing: starting a discussion, for everybody or for groups, answering in one and changing what was written. What is
//! written in a discussion takes the next number there, with its row held, so two who write at once come one after the
//! other; and what is sent twice with the same key is written once.

use std::collections::BTreeSet;

use kampus_access::{Actor, PrincipalId};
use kampus_activities::ModuleId;
use kampus_common::text::fold::folded;
use kampus_common::text::{plain_of_rich, sanitise_rich};
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_courses::GroupId;
use kampus_events::Publish;
use kampus_files::FileId;
use kampus_module::ServiceContext;
use serde::Deserialize;
use serde_json::json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::here::Here;
use super::{MAX_BODY, MAX_TITLE, author, changed, no_message, sql};
use crate::events::{EDITED, WRITTEN};
use crate::jobs::TELL;
use crate::{Forums, Message};

/// How many minutes pass at most between a message and telling those who follow it.
const MINUTES_BEFORE_TELLING: i64 = 5;

/// A discussion somebody starts.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Starting {
    /// Its title.
    pub title: String,
    /// The text of its first message.
    pub body: String,
    /// The files of the message, sent to `activity_forum.files`, in their order.
    #[serde(default)]
    pub files: Vec<FileId>,
    /// The groups it is for, each with a discussion of its own; everybody without any.
    #[serde(default)]
    pub groups: Vec<GroupId>,
    /// What names this sending: the same one again answers with what it wrote the first time.
    #[serde(default)]
    pub key: Option<Uuid>,
}

/// An answer somebody gives.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Answering {
    /// The message it answers; the one that starts the discussion without it.
    #[serde(default)]
    pub parent: Option<Uuid>,
    /// Its text.
    pub body: String,
    /// Its files, sent to `activity_forum.files`, in their order.
    #[serde(default)]
    pub files: Vec<FileId>,
    /// Whether it is for whoever wrote the message it answers, and nobody else.
    #[serde(default)]
    pub private: bool,
    /// What names this sending: the same one again answers with what it wrote the first time.
    #[serde(default)]
    pub key: Option<Uuid>,
}

/// What somebody leaves a message with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Changing {
    /// The title of the discussion, for the message that starts it.
    #[serde(default)]
    pub title: Option<String>,
    /// Its text.
    pub body: String,
    /// Its files, in their order: those it had, and those just sent. The ones left out are deleted.
    #[serde(default)]
    pub files: Vec<FileId>,
}

/// A text and its files, as they are kept.
struct Written {
    /// The text, cleaned up.
    body: String,
    /// What is searched of it.
    words: String,
    /// The files.
    files: Vec<FileId>,
}

/// What is wrong with what somebody writes.
fn invalid(field: &str, rule: &str, most: &impl ToString) -> Error {
    Error::validation(
        "activity_forum.message_invalid",
        vec![FieldError::new(field, rule)],
    )
    .with_param("max", most.to_string())
}

/// A title as it is kept.
fn titled(title: &str) -> Result<String> {
    let title = title.trim().replace('\0', "");
    match title.chars().count() {
        0 => Err(invalid("title", "required", &MAX_TITLE)),
        n if n > MAX_TITLE => Err(invalid("title", "max_length", &MAX_TITLE)),
        _ => Ok(title),
    }
}

/// What is written as it is kept: something to read or to open, within what the forum takes.
fn written(here: &Here, title: Option<&str>, body: &str, files: &[FileId]) -> Result<Written> {
    let body = sanitise_rich(body.trim()).replace('\0', "");
    let plain = plain_of_rich(&body);
    if plain.trim().is_empty() && files.is_empty() {
        return Err(invalid("body", "required", &MAX_BODY));
    }
    if body.chars().count() > MAX_BODY {
        return Err(invalid("body", "max_length", &MAX_BODY));
    }
    if i64::try_from(files.len()).unwrap_or(i64::MAX) > here.rules.max_files {
        return Err(invalid("files", "max", &here.rules.max_files));
    }
    let once: BTreeSet<FileId> = files.iter().copied().collect();
    if once.len() < files.len() {
        return Err(invalid("files", "unique", &here.rules.max_files));
    }
    Ok(Written {
        words: folded([title, Some(&plain)]),
        body,
        files: files.to_vec(),
    })
}

/// Where a message goes in a discussion.
struct Spot {
    /// The discussion.
    discussion: Uuid,
    /// Its number.
    number: i32,
    /// The number of the answer it hangs from.
    thread: i32,
    /// The message it answers.
    parent: Option<Uuid>,
    /// Whoever it is for, when it is private.
    to: Option<Uuid>,
    /// What names the sending.
    key: Option<Uuid>,
}

/// Something that happened to a message, as whoever listens is told.
pub(super) struct Happened {
    /// What happened.
    code: &'static str,
    /// The discussion.
    discussion: Uuid,
    /// The message.
    message: Uuid,
    /// Whoever wrote it.
    account: Option<Uuid>,
    /// Whether it is an answer for one person.
    private: bool,
    /// Whom it is for, when it is private.
    to: Option<Uuid>,
}

/// What happened to a message that was held to be changed.
pub(super) fn happened(code: &'static str, discussion: Uuid, row: &sqlx::postgres::PgRow) -> Happened {
    Happened {
        code,
        discussion,
        message: row.get("id"),
        account: row.get("account_id"),
        private: row.get("private"),
        to: row.get("to_account_id"),
    }
}

/// Refuses whoever may not change a message now.
pub(super) fn may_change(here: &Here, of: &super::list::Kept, row: &sqlx::postgres::PgRow) -> Result<()> {
    let deleted = row.get::<Option<time::OffsetDateTime>, _>("deleted_at").is_some();
    if here.rights.manage && !deleted {
        return Ok(());
    }
    if row.get::<Option<Uuid>, _>("account_id") != here.my_id() || here.me.is_none() {
        return Err(super::denied());
    }
    here.may_answer(&of.placed)?;
    let at = kampus_common::Timestamp::from_offset_date_time(row.get("created_at"));
    if deleted || !here.rules.still_editable(at, here.now) {
        return Err(Error::conflict("activity_forum.too_late"));
    }
    Ok(())
}

impl Forums {
    /// Starts a discussion: one for everybody, or one for each of some groups, with a copy of its files. Needs
    /// `activity_forum.discussion.start`, or `activity_forum.discussion.lead` in a forum of announcements or of questions.
    /// Answers with the discussions, in the order of the groups.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `permission_denied` for whoever may not start them
    /// (`activity_forum.not_yours_to_start`), is in no group (`activity_forum.no_group`) or asks for one that is not
    /// theirs (`activity_forum.other_group`); `conflict` in a forum that is one discussion
    /// (`activity_forum.one_discussion`), out of its dates (`activity_forum.closed`), when they started theirs
    /// (`activity_forum.already_started`) or wrote as much as they may (`activity_forum.limit_reached`); `validation`
    /// (`activity_forum.message_invalid`); and those of attaching a file.
    pub async fn start(
        &self,
        actor: &Actor,
        id: ModuleId,
        starting: &Starting,
        services: &ServiceContext,
    ) -> Result<Vec<Uuid>> {
        let here = self.here(actor, id, services).await?;
        here.may_start()?;
        let me = author(actor)?;
        let title = titled(&starting.title)?;
        let what = written(&here, Some(&title), &starting.body, &starting.files)?;
        let groups = self.reached(&here, &starting.groups).await?;
        let key = |group: Option<Uuid>| {
            let key = starting.key?.as_u128() ^ group.unwrap_or_default().as_u128();
            Some(Uuid::from_u128(key))
        };
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, &format!("{id}.{me}")).await?;
        let mut made = Vec::with_capacity(groups.len());
        for group in &groups {
            if let Some((_, discussion)) = self.sent_in(&mut tx, me, key(*group)).await? {
                made.push(discussion);
            }
        }
        if made.len() == groups.len() {
            return Ok(made);
        }
        if self.has_started_in(&mut tx, &here).await? {
            return Err(Error::conflict("activity_forum.already_started"));
        }
        self.within_limit_in(&mut tx, &here).await?;
        made.clear();
        let mut first = None;
        for group in groups {
            let discussion = Uuid::now_v7();
            sqlx::query(sql(format!(
                "insert into {} (id, course_module_id, of_group, group_id, title, account_id, last_number, messages, last_by)
                 values ($1, $2, $3, $4, $5, $6, 1, 1, $6)",
                self.table("discussion")
            )))
            .bind(discussion)
            .bind(id.as_uuid())
            .bind(group.is_some())
            .bind(group)
            .bind(&title)
            .bind(me.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
            let spot = Spot {
                discussion,
                number: 1,
                thread: 1,
                parent: None,
                to: None,
                key: key(group),
            };
            let message = self.put_in(&mut tx, (me, &spot), &what).await?;
            match first {
                None => {
                    self.keep_files_in(&mut tx, (message, &here), &what.files, me)
                        .await?;
                    first = Some(message);
                }
                Some(first) => {
                    self.copy_files_in(&mut tx, (first, message), here.opened.module.scope)
                        .await?;
                }
            }
            self.takes_part_in(&mut tx, (id, me), (1, 0)).await?;
            self.wrote_in(&mut tx, &here, (message, me), &spot).await?;
            made.push(discussion);
        }
        tx.commit().await.map_err(kampus_db::classify)?;
        Ok(made)
    }

    /// The groups a discussion is started for, each checked, or everybody.
    async fn reached(&self, here: &Here, groups: &[GroupId]) -> Result<Vec<Option<Uuid>>> {
        let groups: BTreeSet<GroupId> = groups.iter().copied().collect();
        if groups.is_empty() {
            if here.grouped() && !here.beyond() {
                return Err(invalid("groups", "required", &1));
            }
            return Ok(vec![None]);
        }
        if !here.grouped() {
            return Err(invalid("groups", "max", &0));
        }
        let other = || Error::permission_denied("activity_forum.other_group");
        let mut reached = Vec::with_capacity(groups.len());
        for group in groups {
            let of_course = self.courses.group(group).await?.course == here.opened.course;
            if !of_course || !(here.beyond() || here.groups.contains(&group.as_uuid())) {
                return Err(other());
            }
            reached.push(Some(group.as_uuid()));
        }
        Ok(reached)
    }

    /// Answers in a discussion, to the message that starts it or to another, to everybody or to its author alone. Needs
    /// `activity_forum.message.answer`, and `activity_forum.message.answer_privately` for the second.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` for a discussion or a message they do not read; `permission_denied` for
    /// whoever may not answer (`activity_forum.not_yours_to_answer`, `activity_forum.other_group`); `conflict` where
    /// nobody does (`activity_forum.not_answered`), when the forum or the discussion is closed
    /// (`activity_forum.closed`, `activity_forum.discussion_closed`), when they wrote as much as they may
    /// (`activity_forum.limit_reached`) and to a message that was deleted or is private
    /// (`activity_forum.not_to_answer`); `validation` (`activity_forum.message_invalid`); and those of attaching a file.
    pub async fn answer(
        &self,
        actor: &Actor,
        discussion: Uuid,
        answering: &Answering,
        services: &ServiceContext,
    ) -> Result<Message> {
        let id = self.module_of(discussion).await?;
        let here = self.here(actor, id, services).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let of = self.discussion_in(&mut conn, &here, discussion).await?;
        drop(conn);
        let me = author(actor)?;
        here.may_answer(&of.placed)?;
        if answering.private && !here.rights.answer_privately {
            return Err(Error::permission_denied("activity_forum.not_yours_to_answer"));
        }
        let what = written(&here, None, &answering.body, &answering.files)?;
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, &format!("{id}.{me}")).await?;
        if let Some((message, there)) = self.sent_in(&mut tx, me, answering.key).await? {
            drop(tx);
            return self.message_of(&here, there, message).await;
        }
        self.within_limit_in(&mut tx, &here).await?;
        let row = sqlx::query(sql(format!(
            "update {} set last_number = last_number + 1, messages = messages + $2,
                 private_messages = private_messages + 1 - $2,
                 last_at = case when $2 = 1 then clock_timestamp() else last_at end,
                 last_by = case when $2 = 1 then $3 else last_by end
             where id = $1 returning last_number, closed_at",
            self.table("discussion")
        )))
        .bind(discussion)
        .bind(i32::from(!answering.private))
        .bind(me.as_uuid())
        .fetch_optional(&mut *tx)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(super::no_discussion)?;
        let closed = row.get::<Option<time::OffsetDateTime>, _>("closed_at").is_some();
        if closed && !here.rights.close {
            return Err(Error::conflict("activity_forum.discussion_closed"));
        }
        let number: i32 = row.get("last_number");
        let mut spot = Spot {
            discussion,
            number,
            thread: number,
            parent: None,
            to: None,
            key: answering.key,
        };
        if answering.parent.is_some() || !of.placed.main {
            self.hang_in(&mut tx, (&here, &of, me), answering, &mut spot)
                .await?;
        }
        let message = self.put_in(&mut tx, (me, &spot), &what).await?;
        self.keep_files_in(&mut tx, (message, &here), &what.files, me)
            .await?;
        self.takes_part_in(&mut tx, (id, me), (0, 1)).await?;
        self.wrote_in(&mut tx, &here, (message, me), &spot).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.message_of(&here, discussion, message).await
    }

    /// Hangs an answer from the message it answers.
    async fn hang_in(
        &self,
        conn: &mut PgConnection,
        (here, of, me): (&Here, &super::list::Kept, PrincipalId),
        answering: &Answering,
        spot: &mut Spot,
    ) -> Result<()> {
        let parent = sqlx::query(sql(format!(
            "select id, number, thread, account_id, private, to_account_id, deleted_at is not null as deleted from {}
             where discussion_id = $1 and (id = $2 or ($2 is null and number = 1))",
            self.table("message")
        )))
        .bind(spot.discussion)
        .bind(answering.parent)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(no_message)?;
        let starts = parent.get::<i32, _>("number") == 1 && !of.placed.main;
        let whose: Option<Uuid> = parent.get("account_id");
        let mine = whose == Some(me.as_uuid());
        let private: bool = parent.get("private");
        let theirs = mine
            || here.reads_private
            || parent.get::<Option<Uuid>, _>("to_account_id") == Some(me.as_uuid());
        if (of.waits && !starts && !mine) || (private && !theirs) {
            return Err(no_message());
        }
        let deleted = parent.get::<bool, _>("deleted") && !starts;
        if deleted || private {
            return Err(Error::conflict("activity_forum.not_to_answer"));
        }
        spot.parent = Some(parent.get("id"));
        if !starts {
            spot.thread = parent.get("thread");
        }
        if answering.private {
            spot.to = whose.filter(|_| !mine);
            if spot.to.is_none() {
                return Err(Error::conflict("activity_forum.not_to_answer"));
            }
        }
        Ok(())
    }

    /// Changes what somebody wrote, and the title of the discussion with the message that starts it. `version` is the one
    /// it was read with. Its author does it for as long as the forum says and while they may write; whoever has
    /// `activity_forum.message.manage`, at any time.
    ///
    /// # Errors
    ///
    /// Those of opening the forum; `not_found` for a message they do not read; `permission_denied` for one of somebody
    /// else; `conflict` (`activity_forum.too_late`) after that time, or for one that was deleted;
    /// `precondition_failed` (`activity_forum.changed`) when it changed meanwhile; `validation`
    /// (`activity_forum.message_invalid`); and those of attaching a file.
    pub async fn edit(
        &self,
        actor: &Actor,
        message: Uuid,
        (changing, version): (&Changing, i32),
        services: &ServiceContext,
    ) -> Result<Message> {
        let (here, of) = self.readable(actor, message, services).await?;
        let me = author(actor)?;
        let mut tx = self.db.begin().await?;
        let row = self.held_in(&mut tx, message).await?;
        may_change(&here, &of, &row)?;
        if row.get::<i32, _>("version") != version {
            return Err(changed());
        }
        let starts = row.get::<i32, _>("number") == 1 && !of.placed.main;
        let title = if starts {
            Some(titled(changing.title.as_deref().unwrap_or_default())?)
        } else {
            None
        };
        let what = written(&here, title.as_deref(), &changing.body, &changing.files)?;
        self.keep_version_in(&mut tx, message).await?;
        if let Some(title) = &title {
            sqlx::query(sql(format!(
                "update {} set title = $2 where id = $1",
                self.table("discussion")
            )))
            .bind(of.id)
            .bind(title)
            .execute(&mut *tx)
            .await
            .map_err(kampus_db::classify)?;
        }
        sqlx::query(sql(format!(
            "update {} set body = $2, words = $3, edited_at = now(), edited_by = $4, version = version + 1
             where id = $1",
            self.table("message")
        )))
        .bind(message)
        .bind(&what.body)
        .bind(&what.words)
        .bind(me.as_uuid())
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        self.keep_files_in(&mut tx, (message, &here), &what.files, me)
            .await?;
        let event = happened(EDITED, of.id, &row);
        self.tell_in(&mut tx, &here, event).await?;
        tx.commit().await.map_err(kampus_db::classify)?;
        self.message_of(&here, of.id, message).await
    }

    /// A message, held until the end of the transaction, with its discussion, which is held first as whoever writes in it
    /// does.
    pub(super) async fn held_in(
        &self,
        conn: &mut PgConnection,
        message: Uuid,
    ) -> Result<sqlx::postgres::PgRow> {
        sqlx::query(sql(format!(
            "select 1 from {} where id = (select discussion_id from {} where id = $1) for update",
            self.table("discussion"),
            self.table("message")
        )))
        .bind(message)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        sqlx::query(sql(format!(
            "select id, discussion_id, number, parent_id, account_id, private, to_account_id, created_at, deleted_at, version,
                 exists (select 1 from {t} c where c.parent_id = m.id) as answered
             from {t} m where id = $1",
            t = self.table("message")
        )))
        .bind(message)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?
        .ok_or_else(no_message)
    }

    /// What somebody already sent with a key: the message and its discussion.
    async fn sent_in(
        &self,
        conn: &mut PgConnection,
        me: PrincipalId,
        key: Option<Uuid>,
    ) -> Result<Option<(Uuid, Uuid)>> {
        let Some(key) = key else {
            return Ok(None);
        };
        let row = sqlx::query(sql(format!(
            "select id, discussion_id from {} where account_id = $1 and sent_key = $2",
            self.table("message")
        )))
        .bind(me.as_uuid())
        .bind(key)
        .fetch_optional(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|row| (row.get("id"), row.get("discussion_id"))))
    }

    /// Refuses whoever wrote as much as they may.
    async fn within_limit_in(&self, conn: &mut PgConnection, here: &Here) -> Result<()> {
        match self.limit_in(conn, here).await? {
            Some(limit) if limit.left == 0 => Err(Error::conflict("activity_forum.limit_reached")
                .with_param("max", limit.messages.to_string())
                .with_param("hours", limit.hours.to_string())),
            _ => Ok(()),
        }
    }

    /// Writes a message in its place, read by whoever wrote it, at the moment its turn came.
    async fn put_in(
        &self,
        conn: &mut PgConnection,
        (me, spot): (PrincipalId, &Spot),
        what: &Written,
    ) -> Result<Uuid> {
        let id = Uuid::now_v7();
        sqlx::query(sql(format!(
            "insert into {} (id, discussion_id, number, thread, parent_id, account_id, body, words, private, to_account_id,
                 sent_key, created_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, clock_timestamp())",
            self.table("message")
        )))
        .bind(id)
        .bind(spot.discussion)
        .bind(spot.number)
        .bind(spot.thread)
        .bind(spot.parent)
        .bind(me.as_uuid())
        .bind(&what.body)
        .bind(&what.words)
        .bind(spot.to.is_some())
        .bind(spot.to)
        .bind(spot.key)
        .execute(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        self.reads_own_in(&mut *conn, (spot.discussion, me.as_uuid()), spot.number)
            .await?;
        self.follows_own_in(conn, (spot.discussion, me.as_uuid())).await?;
        Ok(id)
    }

    /// Counts how much somebody takes part, more or less, and tells the progress when they begin to and when nothing of
    /// theirs is left.
    pub(super) async fn takes_part_in(
        &self,
        conn: &mut PgConnection,
        (module, account): (ModuleId, PrincipalId),
        (discussions, answers): (i32, i32),
    ) -> Result<()> {
        let now: i32 = sqlx::query_scalar(sql(format!(
            "insert into {} as p (id, course_module_id, account_id, discussions, answers)
             values ($5, $1, $2, greatest($3, 0), greatest($4, 0))
             on conflict (course_module_id, account_id) do update
                 set discussions = greatest(p.discussions + $3, 0), answers = greatest(p.answers + $4, 0),
                     last_at = case when $3 + $4 > 0 then now() else p.last_at end
             returning discussions + answers",
            self.table("participant")
        )))
        .bind(module.as_uuid())
        .bind(account.as_uuid())
        .bind(discussions)
        .bind(answers)
        .bind(Uuid::now_v7())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let more = discussions + answers;
        if more > 0 && now == more {
            self.progress.notify_submission_in(conn, module, account).await?;
        } else if more < 0 && now == 0 {
            self.progress
                .withdraw_submission_in(conn, module, account)
                .await?;
        }
        Ok(())
    }

    /// Tells that a message was written, and those who follow it a little later: whoever wrote it may still take it back.
    async fn wrote_in(
        &self,
        conn: &mut PgConnection,
        here: &Here,
        (message, me): (Uuid, PrincipalId),
        spot: &Spot,
    ) -> Result<()> {
        let event = Happened {
            code: WRITTEN,
            discussion: spot.discussion,
            message,
            account: Some(me.as_uuid()),
            private: spot.to.is_some(),
            to: spot.to,
        };
        self.tell_in(&mut *conn, here, event).await?;
        let wait = time::Duration::minutes(here.rules.edit_minutes.clamp(0, MINUTES_BEFORE_TELLING));
        let at = Timestamp::from_offset_date_time(here.now.as_offset_date_time() + wait);
        self.tasks
            .enqueue_in(conn, TELL, &json!({ "message": message }), Some(at))
            .await
            .map(drop)
    }

    /// Tells that something happened to a message. A private one says so and for whom, so that whoever listens tells
    /// nobody else of it.
    pub(super) async fn tell_in(&self, conn: &mut PgConnection, here: &Here, event: Happened) -> Result<()> {
        let payload = json!({
            "module": here.module(),
            "course": here.opened.course,
            "discussion": event.discussion,
            "message": event.message,
            "account": event.account,
            "private": event.private,
            "to": event.to,
        });
        self.publish_in(conn, here, Publish::new(event.code, Some(event.message), payload))
            .await
    }

    /// Publishes something that happened in a forum, by whoever is in it.
    pub(super) async fn publish_in(
        &self,
        conn: &mut PgConnection,
        here: &Here,
        mut event: Publish<'_>,
    ) -> Result<()> {
        event.scope = Some(here.opened.module.scope.as_uuid());
        event.actor = here.my_id();
        self.events.publish_in(conn, event).await.map(drop)
    }
}
