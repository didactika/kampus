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

//! The forum as somebody finds it, and its discussions: those that go first and then by their last message, each with how
//! much of it they have not read.

use std::collections::{BTreeSet, HashMap};

use kampus_access::{Actor, PrincipalId};
use kampus_activities::ModuleId;
use kampus_common::{Cursor, Error, FieldError, PageRequest, Result, Timestamp};
use kampus_courses::GroupId;
use kampus_module::ServiceContext;
use serde::Deserialize;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::here::{Here, Placed};
use super::{MOST_UNREAD, ids_of, no_discussion, sql};
use crate::{Discussion, Discussions, Forum, Forums, Kind, Last, Limit, Main, Named};

/// Which discussions are listed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Listing {
    /// Those of a group.
    pub group: Option<GroupId>,
    /// Those with something the caller has not read.
    #[serde(default)]
    pub unread: bool,
}

/// A discussion as it is kept, with what it is for whoever reads it.
#[derive(Debug, Clone)]
pub(super) struct Kept {
    /// Its identifier.
    pub(super) id: Uuid,
    /// What decides who reads it and who writes in it.
    pub(super) placed: Placed,
    /// Its title.
    pub(super) title: Option<String>,
    /// Whoever started it.
    pub(super) author: Option<Uuid>,
    /// When it was started.
    created_at: Timestamp,
    /// Where it is in the list: when its last message came or, while the answers wait, when it was started.
    listed_at: Timestamp,
    /// How many messages it has, but private ones.
    pub(super) messages: i32,
    /// How many private ones they read.
    own_private: i64,
    /// The number of the last one.
    pub(super) last_number: i32,
    /// Whoever wrote the last one.
    last_by: Option<Uuid>,
    /// Whether it goes first.
    pub(super) pinned: bool,
    /// Up to which message they have read.
    pub(super) read: i32,
    /// Whether the answers of others wait for theirs.
    pub(super) waits: bool,
    /// How many messages they have not read.
    unread: i64,
    /// Whether they said that they follow it, or that they do not want to hear of it.
    follows: Option<bool>,
}

impl Kept {
    /// From its row.
    fn read(row: &PgRow) -> Self {
        let instant = |column: &str| Timestamp::from_offset_date_time(row.get(column));
        Self {
            id: row.get("id"),
            placed: Placed {
                main: row.get("main"),
                of_group: row.get("of_group"),
                group: row.get("group_id"),
                closed_at: row
                    .get::<Option<time::OffsetDateTime>, _>("closed_at")
                    .map(Timestamp::from_offset_date_time),
                last_at: instant("last_at"),
            },
            title: row.get("title"),
            author: row.get("account_id"),
            created_at: instant("created_at"),
            listed_at: instant("listed_at"),
            messages: row.get("messages"),
            own_private: row.get("own_private"),
            last_number: row.get("last_number"),
            last_by: row.get("last_by"),
            pinned: row.get("pinned"),
            read: row.get("read"),
            waits: row.get("waits"),
            unread: row.get("unread"),
            follows: row.get("follows"),
        }
    }

    /// Where it is in the list.
    fn position(&self) -> Cursor {
        let mut bytes = vec![u8::from(self.pinned)];
        bytes.extend_from_slice(Cursor::at_instant(self.listed_at, self.id).as_bytes());
        Cursor::from_bytes(bytes)
    }
}

/// The position a page of discussions starts after.
fn after(cursor: Option<&Cursor>) -> Result<Option<(bool, Timestamp, Uuid)>> {
    let Some(cursor) = cursor else {
        return Ok(None);
    };
    let wrong = || Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]);
    let (pinned, rest) = cursor.as_bytes().split_first().ok_or_else(wrong)?;
    let (at, id) = Cursor::from_bytes(rest.to_vec()).instant()?;
    Ok(Some((*pinned != 0, at, id)))
}

/// What a message is read by, as a condition on `m`: whoever wrote it, whoever it is for and whoever reads private ones
/// read one of these; `$2` is the person and `$3` whether they read private ones.
pub(super) const READ_BY: &str = "(not m.private or $3 or m.to_account_id = $2 or m.account_id = $2)";

/// Which discussions are read, as a condition on `d`: `$4` says that every group is, and `$5` has their own.
pub(super) const IN_REACH: &str = "($4 or not d.of_group or d.group_id = any($5))";

/// When a discussion is listed by, as a value of `d` and `w`: that of its last message or, for whoever does not read the
/// answers yet, that of the question, since the other would tell that somebody answered.
fn listed_at(here: &Here) -> &'static str {
    if here.answers_first() {
        "case when w.waits then d.created_at else d.last_at end"
    } else {
        "d.last_at"
    }
}

impl Forums {
    /// The discussions of a condition on `d`, with what they are for whoever reads them. The first five values bound are
    /// the course module, the person, whether they read private answers, whether they read every group and their groups;
    /// the sixth, whether the answers of others wait for theirs: while they may still give it.
    pub(super) fn discussions_sql(&self, here: &Here, rest: &str) -> String {
        format!(
            "select d.*, coalesce(r.number, 0) as read, w.waits, u.unread, {listed_at} as listed_at,
                 (select f.follows from {following} f where f.discussion_id = d.id and f.account_id = $2) as follows,
                 case when d.private_messages = 0 then 0 when $3 then d.private_messages::bigint else (
                     select count(*) from {message} m where m.discussion_id = d.id and m.private
                         and (m.to_account_id = $2 or m.account_id = $2)) end as own_private
             from {discussion} d
             left join {reading} r on r.discussion_id = d.id and r.account_id = $2
             cross join lateral ({waits}) w
             cross join lateral (
                 select count(*) as unread from (
                     select 1 from {message} m
                     where m.discussion_id = d.id and m.number > coalesce(r.number, 0) and $2 is not null
                         and m.deleted_at is null and m.account_id is distinct from $2 and {READ_BY}
                         and (not w.waits or m.number = 1)
                     limit {MOST_UNREAD}
                 ) as few
             ) u
             where d.course_module_id = $1 and {IN_REACH} {rest}",
            discussion = self.table("discussion"),
            reading = self.table("reading"),
            following = self.table("discussion_following"),
            message = self.table("message"),
            waits = self.waits_sql(here),
            listed_at = listed_at(here),
        )
    }

    /// Whether the answers of others in a discussion, `d`, wait for that of the person, with the values of
    /// [`Self::discussions_sql`].
    pub(super) fn waits_sql(&self, here: &Here) -> String {
        let idle = here.rules.idle_days.map_or_else(String::new, |days| {
            format!("and d.last_at > now() - make_interval(days => {days})")
        });
        format!(
            "select $6 and d.closed_at is null {idle} and d.account_id is distinct from $2 and not exists (
                 select 1 from {} m
                 where m.discussion_id = d.id and m.account_id = $2 and m.number > 1 and not m.private) as waits",
            self.table("message")
        )
    }

    /// A discussion somebody reads, by its identifier.
    pub(super) async fn discussion_in(&self, conn: &mut PgConnection, here: &Here, id: Uuid) -> Result<Kept> {
        let groups: Vec<Uuid> = here.groups.iter().copied().collect();
        let row = sqlx::query(sql(self.discussions_sql(here, "and d.id = $7")))
            .bind(here.module().as_uuid())
            .bind(here.my_id())
            .bind(here.reads_private)
            .bind(here.every_group())
            .bind(&groups)
            .bind(here.answers_first())
            .bind(id)
            .fetch_optional(conn)
            .await
            .map_err(kampus_db::classify)?
            .ok_or_else(no_discussion)?;
        Ok(Kept::read(&row))
    }

    /// The course module a discussion is of.
    ///
    /// # Errors
    ///
    /// `not_found` (`activity_forum.discussion_not_found`) for an unknown one.
    pub async fn module_of(&self, discussion: Uuid) -> Result<ModuleId> {
        let module: Option<Uuid> = sqlx::query_scalar(sql(format!(
            "select course_module_id from {} where id = $1",
            self.table("discussion")
        )))
        .bind(discussion)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        module.map(ModuleId::from_uuid).ok_or_else(no_discussion)
    }

    /// A forum as somebody finds it: whether they may start a discussion, for whom, and what they have not read.
    ///
    /// # Errors
    ///
    /// Those of opening it.
    pub async fn forum(&self, actor: &Actor, id: ModuleId, services: &ServiceContext) -> Result<Forum> {
        let here = self.here(actor, id, services).await?;
        let named = self.groups_of(&here).await?;
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let limit = self.limit_in(&mut conn, &here).await?;
        let mut may = here.may_start();
        if may.is_ok() && self.has_started_in(&mut conn, &here).await? {
            may = Err(Error::conflict("activity_forum.already_started"));
        }
        if may.is_ok() && limit.is_some_and(|limit| limit.left == 0) {
            may = Err(Error::conflict("activity_forum.limit_reached"));
        }
        let groups: Vec<Uuid> = here.groups.iter().copied().collect();
        let unread: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from ({} limit {MOST_UNREAD}) as few",
            self.discussions_sql(
                &here,
                "and d.last_number > coalesce(r.number, 0) and u.unread > 0"
            )
        )))
        .bind(id.as_uuid())
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(here.every_group())
        .bind(&groups)
        .bind(here.answers_first())
        .fetch_one(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let following = self.following_in(&mut conn, &here).await?;
        drop(conn);
        let main = if here.rules.kind == Kind::Single {
            self.main(&here, &named).await?
        } else {
            Vec::new()
        };
        let writes = |group: &&Named| here.beyond() || here.groups.contains(&group.id);
        Ok(Forum {
            kind: here.rules.kind,
            may_start: may.is_ok(),
            why_not: may.err().map(|error| error.code().to_owned()),
            for_everybody: !here.grouped() || here.beyond(),
            groups: named.iter().filter(writes).cloned().collect(),
            rights: here.rights,
            max_files: here.rules.max_files,
            max_file_mb: here.rules.max_file_mb,
            edit_minutes: here.rules.edit_minutes,
            limit,
            unread,
            following,
            main,
        })
    }

    /// The groups of the course somebody reads, by name, where they count.
    async fn groups_of(&self, here: &Here) -> Result<Vec<Named>> {
        if !here.grouped() {
            return Ok(Vec::new());
        }
        let groups = self.courses.groups(&here.actor, here.opened.course).await?;
        Ok(groups
            .into_iter()
            .map(|group| Named {
                id: group.id.as_uuid(),
                name: Some(group.name),
            })
            .filter(|group| here.every_group() || here.groups.contains(&group.id))
            .collect())
    }

    /// How many messages somebody may still write, where there is a limit and it holds for them.
    pub(super) async fn limit_in(&self, conn: &mut PgConnection, here: &Here) -> Result<Option<Limit>> {
        let (Some((messages, hours)), Some(me), false) = (here.rules.limit, here.me, here.rights.lead) else {
            return Ok(None);
        };
        let written: i64 = sqlx::query_scalar(sql(format!(
            "select count(*) from {} m join {} d on d.id = m.discussion_id
             where m.account_id = $1 and m.created_at > now() - make_interval(hours => $2::int)
                 and d.course_module_id = $3",
            self.table("message"),
            self.table("discussion")
        )))
        .bind(me.as_uuid())
        .bind(hours)
        .bind(here.module().as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)?;
        Ok(Some(Limit {
            messages,
            hours,
            left: (messages - written).max(0),
        }))
    }

    /// Whether somebody has already started the one discussion they may.
    pub(super) async fn has_started_in(&self, conn: &mut PgConnection, here: &Here) -> Result<bool> {
        let (true, Some(me), false) = (here.rules.one_each, here.me, here.rights.lead) else {
            return Ok(false);
        };
        sqlx::query_scalar(sql(format!(
            "select exists (select 1 from {} where course_module_id = $1 and account_id = $2)",
            self.table("discussion")
        )))
        .bind(here.module().as_uuid())
        .bind(me.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(kampus_db::classify)
    }

    /// The one discussion of a forum, or one for each group somebody reads where groups count, made the first time
    /// somebody looks for them.
    async fn main(&self, here: &Here, groups: &[Named]) -> Result<Vec<Main>> {
        let wanted: Vec<Option<&Named>> = if here.grouped() {
            groups.iter().map(Some).collect()
        } else {
            vec![None]
        };
        let there = self.mains(here.module()).await?;
        let missing: Vec<Option<Uuid>> = wanted
            .iter()
            .map(|group| group.map(|group| group.id))
            .filter(|group| !there.contains_key(group))
            .collect();
        let there = if missing.is_empty() {
            there
        } else {
            self.make_mains(here.module(), &missing).await?;
            self.mains(here.module()).await?
        };
        Ok(wanted
            .into_iter()
            .filter_map(|group| {
                Some(Main {
                    discussion: *there.get(&group.map(|group| group.id))?,
                    group: group.cloned(),
                })
            })
            .collect())
    }

    /// The discussions of a forum that is one, by their group.
    async fn mains(&self, id: ModuleId) -> Result<HashMap<Option<Uuid>, Uuid>> {
        let rows = sqlx::query(sql(format!(
            "select id, group_id from {} where course_module_id = $1 and main and (group_id is not null or not of_group)",
            self.table("discussion")
        )))
        .bind(id.as_uuid())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|row| (row.get("group_id"), row.get("id")))
            .collect())
    }

    /// Makes the discussions of a forum that is one, once each however many people look for them at the same time.
    async fn make_mains(&self, id: ModuleId, groups: &[Option<Uuid>]) -> Result<()> {
        let mut tx = self.db.begin().await?;
        self.wait_for_in(&mut tx, &format!("{id}.main")).await?;
        sqlx::query(sql(format!(
            "insert into {t} (id, course_module_id, main, of_group, group_id)
             select g.made, $1, true, g.id is not null, g.id from unnest($2::uuid[], $3::uuid[]) as g (id, made)
             where not exists (select 1 from {t} d where d.course_module_id = $1 and d.main
                 and d.group_id is not distinct from g.id and d.of_group = (g.id is not null))",
            t = self.table("discussion")
        )))
        .bind(id.as_uuid())
        .bind(groups)
        .bind(ids_of(groups))
        .execute(&mut *tx)
        .await
        .map_err(kampus_db::classify)?;
        tx.commit().await.map_err(kampus_db::classify)
    }

    /// Waits for what else is done to something of a forum to end.
    pub(super) async fn wait_for_in(&self, conn: &mut PgConnection, what: &str) -> Result<()> {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("{}.{what}", crate::module::NAME))
            .execute(conn)
            .await
            .map(drop)
            .map_err(kampus_db::classify)
    }

    /// A page of the discussions of a forum somebody reads.
    ///
    /// # Errors
    ///
    /// Those of opening it, and `validation` (`common.page_invalid`) for a cursor of another list.
    pub async fn discussions(
        &self,
        actor: &Actor,
        id: ModuleId,
        (listing, page): (Listing, &PageRequest),
        services: &ServiceContext,
    ) -> Result<Discussions> {
        let here = self.here(actor, id, services).await?;
        let from = after(page.after())?;
        let limit = i64::from(page.limit());
        let groups: Vec<Uuid> = here.groups.iter().copied().collect();
        let group = listing.group.map(|group| group.as_uuid());
        let which = "and not d.main and ($7::uuid is null or d.group_id = $7)
             and (not $8 or (d.last_number > coalesce(r.number, 0) and u.unread > 0))";
        let mut conn = self.db.pool().acquire().await.map_err(kampus_db::classify)?;
        let rows = sqlx::query(sql(self.discussions_sql(
            &here,
            &format!(
                "{which} and ($9::boolean is null or (d.pinned, {at}, d.id) < ($9, $10, $11))
             order by d.pinned desc, {at} desc, d.id desc limit $12",
                at = listed_at(&here),
            ),
        )))
        .bind(id.as_uuid())
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(here.every_group())
        .bind(&groups)
        .bind(here.answers_first())
        .bind(group)
        .bind(listing.unread)
        .bind(from.map(|(pinned, ..)| pinned))
        .bind(from.map(|(_, at, _)| at.as_offset_date_time()))
        .bind(from.map(|(.., id)| id))
        .bind(limit + 1)
        .fetch_all(&mut *conn)
        .await
        .map_err(kampus_db::classify)?;
        let total: i64 = if listing.unread {
            sqlx::query_scalar(sql(format!(
                "select count(*) from ({}) as few",
                self.discussions_sql(&here, which)
            )))
            .bind(id.as_uuid())
            .bind(here.my_id())
            .bind(here.reads_private)
            .bind(here.every_group())
            .bind(&groups)
            .bind(here.answers_first())
            .bind(group)
            .bind(true)
            .fetch_one(&mut *conn)
            .await
        } else {
            sqlx::query_scalar(sql(format!(
                "select count(*) from {} d where d.course_module_id = $1 and not d.main
                     and ($2 or not d.of_group or d.group_id = any($3)) and ($4::uuid is null or d.group_id = $4)",
                self.table("discussion")
            )))
            .bind(id.as_uuid())
            .bind(here.every_group())
            .bind(&groups)
            .bind(group)
            .fetch_one(&mut *conn)
            .await
        }
        .map_err(kampus_db::classify)?;
        drop(conn);
        let mut found: Vec<Kept> = rows.iter().map(Kept::read).collect();
        let more = found.len() > usize::try_from(limit).unwrap_or(usize::MAX);
        found.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        let next = found.last().filter(|_| more).map(Kept::position);
        Ok(Discussions {
            items: self.told(&here, found).await?,
            next,
            total,
        })
    }

    /// Discussions as they are told, with the names of whoever wrote and of their groups.
    pub(super) async fn told(&self, here: &Here, rows: Vec<Kept>) -> Result<Vec<Discussion>> {
        let people: Vec<Uuid> = rows
            .iter()
            .flat_map(|row| [row.author, row.last_by])
            .flatten()
            .collect();
        let names = self.names(people).await?;
        let groups = if rows.iter().any(|row| row.placed.group.is_some()) {
            self.group_names(here).await?
        } else {
            HashMap::new()
        };
        Ok(rows
            .into_iter()
            .map(|row| {
                let may = here.may_answer(&row.placed);
                let tells = !row.waits;
                Discussion {
                    id: row.id,
                    group: row.placed.of_group.then(|| Named {
                        id: row.placed.group.unwrap_or_default(),
                        name: row.placed.group.and_then(|id| groups.get(&id).cloned()),
                    }),
                    author: row.author.map(|id| named(&names, id)),
                    created_at: row.created_at,
                    pinned: row.pinned,
                    closed: here.closed(&row.placed),
                    answers: tells
                        .then(|| i64::from(row.messages) - i64::from(!row.placed.main) + row.own_private),
                    unread: row.unread,
                    follows: row
                        .follows
                        .unwrap_or_else(|| here.level.follows(&row.placed, &here.groups)),
                    last: tells.then(|| Last {
                        author: row.last_by.map(|id| named(&names, id)),
                        at: row.placed.last_at,
                    }),
                    answer_first: row.waits,
                    may_answer: may.is_ok(),
                    why_not: may.err().map(|error| error.code().to_owned()),
                    title: row.title,
                }
            })
            .collect())
    }

    /// The names some people show.
    pub(super) async fn names(&self, people: Vec<Uuid>) -> Result<HashMap<Uuid, String>> {
        let people: BTreeSet<Uuid> = people.into_iter().collect();
        if people.is_empty() {
            return Ok(HashMap::new());
        }
        let people: Vec<PrincipalId> = people.into_iter().map(PrincipalId::from_uuid).collect();
        let names = self.users.names(&people).await?;
        Ok(names.into_iter().map(|(id, name)| (id.as_uuid(), name)).collect())
    }

    /// The names of the groups of the course somebody may know of.
    async fn group_names(&self, here: &Here) -> Result<HashMap<Uuid, String>> {
        let groups = self.courses.groups(&here.actor, here.opened.course).await?;
        Ok(groups
            .into_iter()
            .map(|group| (group.id.as_uuid(), group.name))
            .collect())
    }
}

/// Somebody, with the name they show.
pub(super) fn named(names: &HashMap<Uuid, String>, id: Uuid) -> Named {
    Named {
        id,
        name: names.get(&id).cloned(),
    }
}
