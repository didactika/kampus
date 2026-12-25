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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Lists of people in the order of their names, found by the words of those names and read a page at a time: the module
//! that lists them says who may be on the list, and the database orders, searches and cuts it.

use std::collections::{HashMap, HashSet};

use kampus_common::text::fold::{fold, pattern, words};
use kampus_common::{Cursor, Error, FieldError, PageRequest, Result};
use kampus_identity::AccountId;
use sqlx::Row;

use crate::{Users, sql};

/// A line of a list to be ordered by name: what the list knows it by, and whose name it goes by. A person may have more
/// than one line.
pub type Line = (uuid::Uuid, AccountId);

/// A line of a page of a list, with the name its person shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedLine {
    /// What the list knows it by.
    pub key: uuid::Uuid,
    /// The name of the person.
    pub name: String,
}

/// Where a list puts a line of its own: before those of a greater place, whatever the names, and before all that have none.
/// Of two in one place, the name decides.
pub type Placed = (uuid::Uuid, String);

/// A page of a list of people in the order of their names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedPage {
    /// The lines of the page.
    pub lines: Vec<NamedLine>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many lines the search finds in all.
    pub total: i64,
}

/// Who comes before and after somebody in a list of people in the order of their names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    /// The line before.
    pub previous: Option<NamedLine>,
    /// The line after.
    pub next: Option<NamedLine>,
    /// Which one they are, from 1; none when they are not in the list, such as once they no longer are what it finds.
    pub place: Option<i64>,
    /// How many lines the search finds in all.
    pub total: i64,
}

/// The lines of a list with what their names are read from.
struct Listed {
    /// What the list knows each line by.
    keys: Vec<uuid::Uuid>,
    /// The account of each line.
    accounts: Vec<uuid::Uuid>,
    /// The username each shows when their profile has no name.
    spare: Vec<Option<String>>,
    /// The same, folded.
    spare_folded: Vec<Option<String>>,
    /// What goes before the name of each in the order of the list; empty in one that goes by name.
    ahead: Vec<String>,
}

/// What puts a line without a place after all that have one.
const LAST: &str = "\u{7f}";

/// The place of a line in the list: the one the list gave it with the name of its person, folded, and what the list knows it
/// by.
type Place = (String, uuid::Uuid);

/// The place a page starts after.
fn place(page: &PageRequest) -> Result<Option<Place>> {
    page.after()
        .map(|cursor| serde_json::from_slice(cursor.as_bytes()))
        .transpose()
        .map_err(|_| Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")]))
}

impl Users {
    /// The accounts, among those given, that were deleted, for a module that lists people in an order of its own.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn deleted_among(&self, accounts: &[AccountId]) -> Result<HashSet<AccountId>> {
        self.identity.deleted_among(accounts).await
    }

    /// A page of a list of people ordered by the names they show, those whose name has every word of a search when there
    /// is one, ignoring case and accents; for a module that already decided the caller sees these people. Deleted
    /// accounts are left out, and the number of queries does not grow with the list.
    ///
    /// # Errors
    ///
    /// `validation` (`common.page_invalid`) for a cursor of another list, `unavailable` when the database fails.
    pub async fn page_by_name(
        &self,
        lines: &[Line],
        search: Option<&str>,
        page: &PageRequest,
    ) -> Result<NamedPage> {
        self.page_by_place(lines, &[], search, page).await
    }

    /// As [`Users::page_by_name`], with the lines of a list that has an order of its own in the places it gives, such as
    /// the moment something was handed in.
    ///
    /// # Errors
    ///
    /// Those of [`Users::page_by_name`].
    pub async fn page_by_place(
        &self,
        lines: &[Line],
        places: &[Placed],
        search: Option<&str>,
        page: &PageRequest,
    ) -> Result<NamedPage> {
        let after = place(page)?;
        let listed = self.listed(lines, places).await?;
        let rows = sqlx::query(sql(format!(
            "with {named},
             found as materialized (select * from named where folded like all ($8::text[]))
             select t.total, f.key, f.place, f.name
             from (select count(*) as total from found) t
             left join lateral (
                 select * from found where $7::text is null or (place, key) > ($7::text collate \"C\", $8::uuid)
                 order by place, key limit $9
             ) f on true
             order by f.place, f.key",
            named = self.named()
        )))
        .bind(&listed.keys)
        .bind(&listed.accounts)
        .bind(&listed.spare)
        .bind(&listed.spare_folded)
        .bind(&listed.ahead)
        .bind(patterns(search))
        .bind(after.as_ref().map(|(name, _)| name.as_str()))
        .bind(after.as_ref().map(|(_, key)| *key))
        .bind(i64::from(page.limit()) + 1)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let total = rows.first().map_or(0, |r| r.get("total"));
        let mut found: Vec<(Place, String)> = rows
            .iter()
            .filter_map(|r| {
                r.get::<Option<uuid::Uuid>, _>("key")
                    .map(|key| ((r.get("place"), key), r.get("name")))
            })
            .collect();
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let more = found.len() > limit;
        found.truncate(limit);
        let next = found
            .last()
            .filter(|_| more)
            .map(|(place, _)| serde_json::to_vec(place).map(Cursor::from_bytes))
            .transpose()
            .map_err(|e| Error::internal("users.cursor_unwritable").with_source(e))?;
        Ok(NamedPage {
            lines: found
                .into_iter()
                .map(|((_, key), name)| NamedLine { key, name })
                .collect(),
            next,
            total,
        })
    }

    /// Who comes before and after somebody in a list as that of [`Users::page_by_name`], who may no longer be in it: a
    /// person goes on through a list from where they were, also once what they did took the one they were at out of it.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn beside_by_name(&self, lines: &[Line], search: Option<&str>, who: Line) -> Result<Beside> {
        self.beside_by_place(lines, &[], search, who).await
    }

    /// As [`Users::beside_by_name`], in a list as that of [`Users::page_by_place`]: whoever is no longer in it is where its
    /// places put them, so these have them too.
    ///
    /// # Errors
    ///
    /// Those of [`Users::beside_by_name`].
    pub async fn beside_by_place(
        &self,
        lines: &[Line],
        places: &[Placed],
        search: Option<&str>,
        who: Line,
    ) -> Result<Beside> {
        let is_listed = lines.iter().any(|(key, _)| *key == who.0);
        let mut lines = lines.to_vec();
        if !is_listed {
            lines.push(who);
        }
        let named = self.listed(&lines, places).await?;
        let row = sqlx::query(sql(format!(
            "with {all},
             found as materialized (select * from named where folded like all ($6::text[]) and ($7 or key <> $8)),
             here as (select place, key from named where key = $8)
             select t.total, t.earlier, t.listed, p.key as previous, p.name as previous_name, n.key as next, n.name as next_name
             from (
                 select count(*) as total, count(*) filter (where (f.place, f.key) < (h.place, h.key)) as earlier,
                        coalesce(bool_or(f.key = h.key), false) as listed
                 from found f left join here h on true
             ) t
             left join lateral (
                 select f.key, f.name from found f join here h on (f.place, f.key) < (h.place, h.key)
                 order by f.place desc, f.key desc limit 1
             ) p on true
             left join lateral (
                 select f.key, f.name from found f join here h on (f.place, f.key) > (h.place, h.key)
                 order by f.place, f.key limit 1
             ) n on true",
            all = self.named()
        )))
        .bind(&named.keys)
        .bind(&named.accounts)
        .bind(&named.spare)
        .bind(&named.spare_folded)
        .bind(&named.ahead)
        .bind(patterns(search))
        .bind(is_listed)
        .bind(who.0)
        .fetch_one(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let line = |key: &str, name: &str| {
            row.get::<Option<uuid::Uuid>, _>(key).map(|key| NamedLine {
                key,
                name: row.get(name),
            })
        };
        Ok(Beside {
            previous: line("previous", "previous_name"),
            next: line("next", "next_name"),
            place: row
                .get::<bool, _>("listed")
                .then(|| row.get::<i64, _>("earlier") + 1),
            total: row.get("total"),
        })
    }

    /// Some lines with what their names are read from, without those of deleted accounts.
    async fn listed(&self, lines: &[Line], places: &[Placed]) -> Result<Listed> {
        let accounts: Vec<AccountId> = lines.iter().map(|(_, account)| *account).collect();
        let deleted = self.identity.deleted_among(&accounts).await?;
        let (keys, accounts): (Vec<uuid::Uuid>, Vec<uuid::Uuid>) = lines
            .iter()
            .filter(|(_, account)| !deleted.contains(account))
            .map(|(key, account)| (*key, account.as_uuid()))
            .unzip();
        let nameless: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select unnest($1::uuid[]) except select account_id from {} where account_id = any($1) and search_name <> ''",
            self.table("profile")
        )))
        .bind(&accounts)
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let nameless: Vec<AccountId> = nameless.into_iter().map(AccountId::from_uuid).collect();
        let usernames = self.identity.usernames(&nameless).await?;
        let usernames: HashMap<uuid::Uuid, String> = usernames
            .into_iter()
            .map(|(account, name)| (account.as_uuid(), name))
            .collect();
        let spare: Vec<Option<String>> = accounts.iter().map(|a| usernames.get(a).cloned()).collect();
        let spare_folded = spare
            .iter()
            .map(|name| name.as_deref().map(fold))
            .collect();
        let places: HashMap<&uuid::Uuid, &String> = places.iter().map(|(key, place)| (key, place)).collect();
        let ahead = keys
            .iter()
            .map(|key| match places.get(key) {
                Some(place) => format!("{place} "),
                None if places.is_empty() => String::new(),
                None => LAST.to_owned(),
            })
            .collect();
        Ok(Listed {
            keys,
            accounts,
            spare,
            spare_folded,
            ahead,
        })
    }

    /// The query, named `named`, of the lines of a list with the names they show and are ordered by; its first five values
    /// are those of [`Listed`], a line each: joined by their account instead, a plan that takes them for few compares every
    /// one of them with all the others.
    fn named(&self) -> String {
        format!(
            "called as (
                 select l.key, l.ahead, coalesce(nullif(p.search_name, ''), l.folded, '') collate \"C\" as folded,
                        case when p.search_name <> '' then {SHOWN} else coalesce(l.spare, '') end as name
                 from unnest($1::uuid[], $2::uuid[], $3::text[], $4::text[], $5::text[])
                      as l (key, account_id, spare, folded, ahead)
                 left join {} p on p.account_id = l.account_id
             ),
             named as (select key, folded, name, (ahead || folded) collate \"C\" as place from called)",
            self.table("profile")
        )
    }
}

/// What the name of somebody has to match for each word of a search.
fn patterns(search: Option<&str>) -> Vec<String> {
    words(search.unwrap_or_default())
        .iter()
        .map(|word| pattern(word))
        .collect()
}

/// The name a profile shows: the one its person chose, or their given and family names.
const SHOWN: &str = "coalesce(nullif(trim(p.display_name), ''),
                                      nullif(trim(concat_ws(' ', p.given_name, p.family_name)), ''), '')";
