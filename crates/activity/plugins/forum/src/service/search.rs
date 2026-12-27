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

//! Finding what was written: every word of a search somewhere in a message or in the title of its discussion, whatever
//! its accents and capitals, the latest first, and only among what the person reads.

use kampus_access::Actor;
use kampus_activities::ModuleId;
use kampus_common::text::fold::{fold, pattern, words};
use kampus_common::text::plain_of_rich;
use kampus_common::{Error, FieldError, Result, Timestamp};
use kampus_module::ServiceContext;
use sqlx::Row;
use uuid::Uuid;

use super::list::{IN_REACH, READ_BY, named};
use super::sql;
use crate::{Forums, Found};

/// How many messages a search finds at most: past them, more words are needed.
const MOST: i64 = 50;

/// How many characters are shown around what was found.
const AROUND: usize = 200;

/// How many of them go before it.
const BEFORE: usize = 60;

/// The words around the first of those searched, or the start of the text when none is in it.
fn around(text: &str, searched: &[String]) -> String {
    let letters: Vec<char> = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect();
    let mut plain = String::with_capacity(letters.len());
    let mut from = Vec::with_capacity(letters.len());
    for (index, letter) in letters.iter().enumerate() {
        let folded = fold(&letter.to_string());
        from.extend(std::iter::repeat_n(index, folded.len()));
        plain.push_str(&folded);
    }
    let first = searched
        .iter()
        .filter_map(|word| plain.find(word.as_str()))
        .min()
        .and_then(|at| from.get(at).copied())
        .unwrap_or(0);
    let start = first.saturating_sub(BEFORE);
    let start = letters[start..first]
        .iter()
        .position(|letter| *letter == ' ')
        .filter(|_| start > 0)
        .map_or(start, |space| start + space + 1);
    let end = (start + AROUND).min(letters.len());
    let mut told: String = letters[start..end].iter().collect();
    if start > 0 {
        told.insert(0, '\u{2026}');
    }
    if end < letters.len() {
        told.push('\u{2026}');
    }
    told
}

impl Forums {
    /// The latest messages of a forum with every word of a search, up to fifty, among those somebody reads.
    ///
    /// # Errors
    ///
    /// Those of opening the forum, and `validation` (`activity_forum.search_invalid`) for a search without two letters.
    pub async fn search(
        &self,
        actor: &Actor,
        id: ModuleId,
        search: &str,
        services: &ServiceContext,
    ) -> Result<Vec<Found>> {
        let here = self.here(actor, id, services).await?;
        let searched = words(search);
        if searched.iter().all(|word| word.chars().count() < 2) || searched.len() > 10 {
            return Err(Error::validation(
                "activity_forum.search_invalid",
                vec![FieldError::new("search", "min_length")],
            ));
        }
        let groups: Vec<Uuid> = here.groups.iter().copied().collect();
        let patterns: Vec<String> = searched.iter().map(|word| pattern(word)).collect();
        let rows = sqlx::query(sql(format!(
            "with kept as materialized (
                 select d.id, d.title, w.waits from {discussion} d cross join lateral ({waits}) w
                 where d.course_module_id = $1 and {IN_REACH})
             select m.id, m.discussion_id, m.account_id, m.created_at, m.body, k.title
             from kept k join {message} m on m.discussion_id = k.id
             where m.deleted_at is null and {READ_BY} and (not k.waits or m.number = 1 or m.account_id = $2)
                 and m.words like all($7)
             order by m.created_at desc, m.id desc limit {MOST}",
            discussion = self.table("discussion"),
            message = self.table("message"),
            waits = self.waits_sql(&here),
        )))
        .bind(id.as_uuid())
        .bind(here.my_id())
        .bind(here.reads_private)
        .bind(here.every_group())
        .bind(&groups)
        .bind(here.answers_first())
        .bind(&patterns)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let people: Vec<Uuid> = rows.iter().filter_map(|row| row.get("account_id")).collect();
        let names = self.names(people).await?;
        Ok(rows
            .iter()
            .map(|row| Found {
                message: row.get("id"),
                discussion: row.get("discussion_id"),
                title: row.get("title"),
                author: row
                    .get::<Option<Uuid>, _>("account_id")
                    .map(|person| named(&names, person)),
                created_at: Timestamp::from_offset_date_time(row.get("created_at")),
                around: around(&plain_of_rich(row.get("body")), &searched),
            })
            .collect())
    }
}
