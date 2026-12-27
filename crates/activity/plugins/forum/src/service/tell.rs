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

//! Telling people of a message, only where they would find it: whoever wrote it, whoever has already read it, whoever still
//! has to answer to read it and whoever may not open the forum are not told, however they follow it.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use kampus_access::{PrincipalId, ScopeId, ScopeKind};
use kampus_activities::{Admitted, ModuleId};
use kampus_common::{Clock, Error, Result, SystemClock, Timestamp};
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{GroupId, GroupMode};
use kampus_module::ServiceContext;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use super::rules::{self, Rules};
use super::{ids_of, sql};
use crate::module::NAME;
use crate::permissions::{LEAD, MANAGE};
use crate::settings::notifications::{ANNOUNCEMENT, ANSWER, DISCUSSION};
use crate::{Forums, Kind, Told};

/// Some people.
pub(super) type People = BTreeSet<PrincipalId>;

/// A message, by what decides who is told of it.
#[derive(Debug, Clone)]
pub(super) struct Said {
    /// The message.
    pub(super) message: Uuid,
    /// Its discussion.
    pub(super) discussion: Uuid,
    /// The course module of the forum.
    pub(super) module: ModuleId,
    /// The title of the discussion.
    pub(super) title: Option<String>,
    /// Its number.
    number: i32,
    /// Whoever wrote it.
    author: Option<Uuid>,
    /// Whether it is for one person alone.
    private: bool,
    /// Whoever it is for.
    to: Option<Uuid>,
    /// Whether the discussion is the one of the forum.
    main: bool,
    /// Whether the discussion is of a group, also when the group is gone.
    of_group: bool,
    /// The group.
    group: Option<Uuid>,
    /// Whoever started the discussion.
    starter: Option<Uuid>,
    /// When the discussion was closed.
    closed_at: Option<Timestamp>,
    /// When something was last written in it.
    last_at: Timestamp,
}

impl Said {
    /// Whether it starts a discussion.
    fn starts(&self) -> bool {
        self.number == 1 && !self.main
    }

    /// Whether whoever is told of so much is told of it.
    fn within(&self, told: Told) -> bool {
        told == Told::Everything || (told == Told::Started && self.starts())
    }

    /// The type of notification that tells of it.
    fn tells(&self, rules: &Rules) -> &'static str {
        match (self.starts(), rules.kind) {
            (true, Kind::Announcements) => ANNOUNCEMENT,
            (true, _) => DISCUSSION,
            (false, _) => ANSWER,
        }
    }
}

/// People by their identifiers.
fn people(ids: impl IntoIterator<Item = Uuid>) -> People {
    ids.into_iter().map(PrincipalId::from_uuid).collect()
}

/// Their identifiers.
pub(super) fn ids(people: &People) -> Vec<Uuid> {
    people.iter().map(PrincipalId::as_uuid).collect()
}

impl Forums {
    /// Tells of a message to those who follow its discussion, or so much of its forum, once each however many times it
    /// runs; those who take it once a day find it in their next summary. Returns how many it reached. A message that was
    /// deleted tells nobody.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn tell(&self, message: Uuid, services: &ServiceContext) -> Result<u64> {
        let Some(said) = self.said(message).await? else {
            return Ok(0);
        };
        let Some(forum) = self.activities.admitted(said.module, NAME, &[], services).await? else {
            return Ok(0);
        };
        let rules = rules::of(&forum.module.settings, 0);
        let followers = self.followers(&said, &rules, &forum).await?;
        let Some((forum, readers)) = self.readers(&said, &followers, services).await? else {
            return Ok(0);
        };
        let daily = self.keep_for_the_day(&said, &readers).await?;
        let now: Vec<PrincipalId> = readers.difference(&daily).copied().collect();
        let mut reached = u64::try_from(daily.len()).unwrap_or(u64::MAX);
        if !now.is_empty() {
            let payload = json!({
                "about": said.title.as_ref().unwrap_or(&forum.module.title),
                "module": said.module,
                "course": forum.course,
                "course_name": self.courses.course(forum.course).await?.full_name,
                "asked": { "discussion": said.discussion, "message": said.message },
            });
            let campus = self.campus_of(forum.module.scope).await?;
            reached += self
                .notify
                .notify_people(said.tells(&rules), (campus, &now), &payload, &message.to_string())
                .await?;
        }
        Ok(reached)
    }

    /// The campus something is in.
    pub(super) async fn campus_of(&self, scope: ScopeId) -> Result<ScopeId> {
        let path = self.access.path_of(scope).await?;
        path.into_iter()
            .find(|above| above.kind == ScopeKind::Campus)
            .map(|campus| campus.id)
            .ok_or_else(|| Error::not_found("access.scope_not_found"))
    }

    /// A message that somebody may be told of: none when it is gone.
    pub(super) async fn said(&self, message: Uuid) -> Result<Option<Said>> {
        let row = sqlx::query(sql(format!(
            "select m.number, m.account_id, m.private, m.to_account_id, d.id as discussion, d.course_module_id, d.title,
                 d.main, d.of_group, d.group_id, d.account_id as starter, d.closed_at, d.last_at
             from {} m join {} d on d.id = m.discussion_id where m.id = $1 and m.deleted_at is null",
            self.table("message"),
            self.table("discussion")
        )))
        .bind(message)
        .fetch_optional(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(row.map(|row| Said {
            message,
            discussion: row.get("discussion"),
            module: ModuleId::from_uuid(row.get("course_module_id")),
            title: row.get("title"),
            number: row.get("number"),
            author: row.get("account_id"),
            private: row.get("private"),
            to: row.get("to_account_id"),
            main: row.get("main"),
            of_group: row.get("of_group"),
            group: row.get("group_id"),
            starter: row.get("starter"),
            closed_at: row
                .get::<Option<time::OffsetDateTime>, _>("closed_at")
                .map(Timestamp::from_offset_date_time),
            last_at: Timestamp::from_offset_date_time(row.get("last_at")),
        }))
    }

    /// Who follows a message: those who follow its discussion and those who are told of so much of the forum, but whoever
    /// does not want to hear of the discussion. Whoever chose nothing is told of what the forum says, in the discussions
    /// of everybody and of their own groups. One for a person alone is followed by them.
    async fn followers(&self, said: &Said, rules: &Rules, forum: &Admitted) -> Result<People> {
        let of_discussion = self
            .answers_of(
                "discussion_following",
                ("discussion_id", said.discussion),
                "follows",
            )
            .await?;
        let muted: Vec<Uuid> = said_no(&of_discussion);
        let mut found: HashSet<Uuid> = if said.private {
            said.to.into_iter().collect()
        } else {
            let chosen: BTreeMap<Uuid, Told> = self
                .answers_of("following", ("course_module_id", said.module.as_uuid()), "told")
                .await?
                .into_iter()
                .map(|(person, told)| (person, Told::read(&told)))
                .collect();
            let mut found: HashSet<Uuid> = of_discussion
                .iter()
                .filter(|(_, follows)| follows == "true")
                .map(|(person, _)| *person)
                .collect();
            found.extend(
                chosen
                    .iter()
                    .filter(|(_, told)| said.within(**told))
                    .map(|(person, _)| *person),
            );
            if said.within(rules.told) {
                let near = match (said.of_group, said.group) {
                    (false, _) => self.courses.participants_of(forum.course).await?,
                    (true, Some(group)) => {
                        let group = GroupId::from_uuid(group);
                        self.courses.members_of_groups(&[group]).await?
                    }
                    (true, None) => Vec::new(),
                };
                let whatever = rules.always && said.starts();
                found.extend(
                    near.iter()
                        .map(PrincipalId::as_uuid)
                        .filter(|person| whatever || !chosen.contains_key(person)),
                );
            }
            found
        };
        for person in &muted {
            found.remove(person);
        }
        if let Some(author) = said.author {
            found.remove(&author);
        }
        Ok(people(found))
    }

    /// What people said of a forum or of a discussion, each with a word.
    async fn answers_of(
        &self,
        table: &str,
        (column, of): (&str, Uuid),
        word: &str,
    ) -> Result<Vec<(Uuid, String)>> {
        sqlx::query_as(sql(format!(
            "select account_id, {word}::text from {} where {column} = $1",
            self.table(table)
        )))
        .bind(of)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)
    }

    /// Who of some people would find a message and has not read it, with the forum; none when it is gone.
    pub(super) async fn readers(
        &self,
        said: &Said,
        among: &People,
        services: &ServiceContext,
    ) -> Result<Option<(Admitted, People)>> {
        let read: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "select account_id from {} where discussion_id = $1 and number >= $2 and account_id = any($3)",
            self.table("reading")
        )))
        .bind(said.discussion)
        .bind(said.number)
        .bind(ids(among))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let left: Vec<PrincipalId> = among.difference(&people(read)).copied().collect();
        let Some(forum) = self
            .activities
            .admitted(said.module, NAME, &left, services)
            .await?
        else {
            return Ok(None);
        };
        let mut found = forum.people.clone();
        let scope = forum.module.scope;
        let modes = self.courses.group_modes(&[scope]).await?;
        if said.of_group && modes.get(&scope) == Some(&GroupMode::Separate) {
            let mut theirs = self.holding(&found, &[GROUPS_ACCESS_ALL], scope).await?;
            if let Some(group) = said.group {
                let members = self
                    .courses
                    .members_of_groups(&[GroupId::from_uuid(group)])
                    .await?;
                theirs.extend(members);
            }
            found.retain(|person| theirs.contains(person));
        }
        let rules = rules::of(&forum.module.settings, 0);
        if self.waits_for_theirs(said, &rules, &forum).await? {
            let mut theirs = self.holding(&found, &[LEAD, MANAGE], scope).await?;
            let answered: Vec<Uuid> = sqlx::query_scalar(sql(format!(
                "select distinct account_id from {} where discussion_id = $1 and number > 1 and not private
                     and account_id = any($2)",
                self.table("message")
            )))
            .bind(said.discussion)
            .bind(ids(&found))
            .fetch_all(self.db.pool())
            .await
            .map_err(kampus_db::classify)?;
            theirs.extend(people(answered.into_iter().chain(said.starter)));
            found.retain(|person| theirs.contains(person));
        }
        Ok(Some((forum, found)))
    }

    /// Whether a message is an answer that others read once they gave theirs, while they may.
    async fn waits_for_theirs(&self, said: &Said, rules: &Rules, forum: &Admitted) -> Result<bool> {
        if rules.kind != Kind::Questions || said.number == 1 || said.private {
            return Ok(false);
        }
        let now = SystemClock.now();
        let closed = rules.closed((said.main, said.closed_at), said.last_at, now);
        Ok(closed.is_none() && !self.activities.closed_to_everybody(&forum.module, now).await?)
    }

    /// Those of some people who hold one of some permissions.
    async fn holding(&self, among: &People, permissions: &[&str], scope: ScopeId) -> Result<People> {
        let among: Vec<PrincipalId> = among.iter().copied().collect();
        let mut found = People::new();
        for permission in permissions {
            found.extend(self.access.holding_among(&among, permission, scope).await?);
        }
        Ok(found)
    }

    /// Keeps a message for the summary of those who take one each day; answers with them.
    async fn keep_for_the_day(&self, said: &Said, among: &People) -> Result<People> {
        let among = ids(among);
        let kept: Vec<Uuid> = sqlx::query_scalar(sql(format!(
            "with daily as materialized (select p.account_id, w.made from unnest($2::uuid[], $3::uuid[]) as w (person, made)
                 join {} p on p.account_id = w.person where p.daily),
             kept as (insert into {} (id, message_id, account_id)
                 select made, $1, account_id from daily on conflict (message_id, account_id) do nothing)
             select account_id from daily",
            self.table("person"),
            self.table("summary_item")
        )))
        .bind(said.message)
        .bind(&among)
        .bind(ids_of(&among))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(people(kept))
    }
}

/// Those who do not want to hear of a discussion.
fn said_no(answers: &[(Uuid, String)]) -> Vec<Uuid> {
    answers
        .iter()
        .filter(|(_, follows)| follows == "false")
        .map(|(person, _)| *person)
        .collect()
}
