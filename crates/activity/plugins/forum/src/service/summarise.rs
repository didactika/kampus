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

//! The summary of a day: what was kept for each person since the last one, looked at again as it is now, in one notification
//! with how many messages there are in each discussion.

use std::collections::BTreeMap;

use kampus_access::{PrincipalId, ScopeId};
use kampus_activities::ModuleId;
use kampus_common::Result;
use kampus_courses::CourseId;
use kampus_module::ServiceContext;
use serde_json::{Value, json};
use uuid::Uuid;

use super::sql;
use super::tell::{People, Said};
use crate::Forums;
use crate::settings::notifications::SUMMARY;

/// How many discussions a summary names.
const MOST_NAMED: usize = 10;

/// Something that happened in a day, as it is told.
struct Happened {
    /// The message.
    said: Said,
    /// The title of its discussion or, without one, of its forum.
    title: String,
    /// The course.
    course: CourseId,
    /// The name of the course.
    course_name: String,
    /// The campus.
    campus: ScopeId,
}

/// The discussions of some messages, each with how many there are, in the order they came.
fn counted<'h>(of: &[&'h Happened]) -> Vec<(&'h Happened, usize)> {
    let mut found: Vec<(&Happened, usize)> = Vec::new();
    for one in of {
        match found
            .iter_mut()
            .find(|(other, _)| other.said.discussion == one.said.discussion)
        {
            Some((_, count)) => *count += 1,
            None => found.push((one, 1)),
        }
    }
    found
}

/// What a summary says of some messages.
fn told(of: &[&Happened]) -> Value {
    let discussions = counted(of);
    let lines: Vec<String> = discussions
        .iter()
        .take(MOST_NAMED)
        .map(|(one, count)| format!("{} · {} ({count})", one.title, one.course_name))
        .collect();
    let titles: Vec<&str> = discussions
        .iter()
        .take(3)
        .map(|(one, _)| one.title.as_str())
        .collect();
    let mut told = json!({
        "about": titles.join(", "),
        "list": lines.join("\n"),
        "messages": of.len(),
        "discussions": discussions.len(),
    });
    if let Some((one, _)) = discussions.first() {
        let same_course = discussions.iter().all(|(other, _)| other.course == one.course);
        let same_forum = discussions
            .iter()
            .all(|(other, _)| other.said.module == one.said.module);
        if same_course {
            told["course"] = json!(one.course);
            told["course_name"] = json!(one.course_name);
        }
        if same_forum {
            told["module"] = json!(one.said.module);
        }
        if discussions.len() == 1 {
            told["asked"] = json!({ "discussion": one.said.discussion, "message": one.said.message });
        }
    }
    told
}

impl Forums {
    /// Sends each person who takes it once a day what was kept for them, but what they have read or would no longer find.
    /// Returns how many people it told.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails; what was kept stays for the next time then, and nobody is told twice.
    pub async fn summarise(&self, services: &ServiceContext) -> Result<u64> {
        let kept: Vec<(Uuid, Vec<Uuid>)> = sqlx::query_as(sql(format!(
            "select message_id, array_agg(account_id order by account_id) from {} group by message_id order by message_id",
            self.table("summary_item")
        )))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut happened: Vec<Happened> = Vec::new();
        let mut of_each: BTreeMap<PrincipalId, Vec<usize>> = BTreeMap::new();
        let mut campuses: BTreeMap<ModuleId, (ScopeId, String)> = BTreeMap::new();
        for (message, people) in &kept {
            let Some(said) = self.said(*message).await? else {
                continue;
            };
            let people: People = people.iter().copied().map(PrincipalId::from_uuid).collect();
            let Some((forum, readers)) = self.readers(&said, &people, services).await? else {
                continue;
            };
            let (campus, course_name) = if let Some(known) = campuses.get(&said.module) {
                known.clone()
            } else {
                let campus = self.campus_of(forum.module.scope).await?;
                let course = self.courses.course(forum.course).await?;
                campuses
                    .entry(said.module)
                    .or_insert((campus, course.full_name))
                    .clone()
            };
            for person in readers {
                of_each.entry(person).or_default().push(happened.len());
            }
            happened.push(Happened {
                title: said.title.clone().unwrap_or(forum.module.title),
                said,
                course: forum.course,
                course_name,
                campus,
            });
        }
        let reached = self.send(&happened, of_each).await?;
        // Only what was read above: a message may be kept for more people in the meantime.
        let (messages, people): (Vec<Uuid>, Vec<Uuid>) = kept
            .iter()
            .flat_map(|(message, people)| people.iter().map(|person| (*message, *person)))
            .unzip();
        sqlx::query(sql(format!(
            "delete from {} i using unnest($1::uuid[], $2::uuid[]) as done (message, person)
             where i.message_id = done.message and i.account_id = done.person",
            self.table("summary_item")
        )))
        .bind(&messages)
        .bind(&people)
        .execute(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(reached)
    }

    /// Sends the summaries: one statement for all those for whom the same happened, as in a course with announcements.
    async fn send(&self, happened: &[Happened], of_each: BTreeMap<PrincipalId, Vec<usize>>) -> Result<u64> {
        let mut alike: BTreeMap<(ScopeId, Vec<usize>), Vec<PrincipalId>> = BTreeMap::new();
        for (person, places) in of_each {
            let mut by_campus: BTreeMap<ScopeId, Vec<usize>> = BTreeMap::new();
            for place in places {
                by_campus.entry(happened[place].campus).or_default().push(place);
            }
            for (campus, places) in by_campus {
                alike.entry((campus, places)).or_default().push(person);
            }
        }
        let mut reached = 0;
        for ((campus, places), people) in alike {
            let of: Vec<&Happened> = places.iter().map(|place| &happened[*place]).collect();
            let Some(last) = of.last().map(|one| one.said.message) else {
                continue;
            };
            reached += self
                .notify
                .notify_people(SUMMARY, (campus, &people), &told(&of), &last.to_string())
                .await?;
        }
        Ok(reached)
    }
}
