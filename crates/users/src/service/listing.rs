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

use std::collections::HashSet;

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

/// The place of a line in the list: the name of its person, folded, and what the list knows it by.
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
        let after = place(page)?;
        let listed: Vec<AccountId> = lines.iter().map(|(_, account)| *account).collect();
        let deleted = self.identity.deleted_among(&listed).await?;
        let lines: Vec<Line> = lines
            .iter()
            .copied()
            .filter(|(_, account)| !deleted.contains(account))
            .collect();
        let keys: Vec<uuid::Uuid> = lines.iter().map(|(key, _)| *key).collect();
        let accounts: Vec<uuid::Uuid> = lines.iter().map(|(_, account)| account.as_uuid()).collect();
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
        let (spare, spare_names): (Vec<uuid::Uuid>, Vec<&str>) = usernames
            .iter()
            .map(|(account, name)| (account.as_uuid(), name.as_str()))
            .unzip();
        let spare_folded: Vec<String> = spare_names.iter().map(|name| fold(name)).collect();
        let patterns: Vec<String> = words(search.unwrap_or_default())
            .iter()
            .map(|word| pattern(word))
            .collect();
        let rows = sqlx::query(sql(format!(
            "with found as materialized (
                 select l.key, coalesce(nullif(p.search_name, ''), s.folded, '') collate \"C\" as folded,
                        case when p.search_name <> '' then {SHOWN} else coalesce(s.name, '') end as name
                 from unnest($1::uuid[], $2::uuid[]) as l (key, account_id)
                 left join {} p on p.account_id = l.account_id
                 left join unnest($3::uuid[], $4::text[], $5::text[]) as s (account_id, name, folded)
                     on s.account_id = l.account_id
                 where coalesce(nullif(p.search_name, ''), s.folded, '') like all ($6::text[])
             )
             select t.total, f.key, f.folded, f.name
             from (select count(*) as total from found) t
             left join lateral (
                 select * from found where $7::text is null or (folded, key) > ($7::text collate \"C\", $8::uuid)
                 order by folded, key limit $9
             ) f on true
             order by f.folded, f.key",
            self.table("profile")
        )))
        .bind(&keys)
        .bind(&accounts)
        .bind(&spare)
        .bind(&spare_names)
        .bind(&spare_folded)
        .bind(&patterns)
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
                    .map(|key| ((r.get("folded"), key), r.get("name")))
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
}

/// The name a profile shows: the one its person chose, or their given and family names.
const SHOWN: &str = "coalesce(nullif(trim(p.display_name), ''),
                                      nullif(trim(concat_ws(' ', p.given_name, p.family_name)), ''), '')";
