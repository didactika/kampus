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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The directory of a campus: its accounts a page at a time, newest first, found by words of their username
//! or email and kept by status and kind, for whoever reads the accounts of the campus.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Cursor, Error, FieldError, Page, PageRequest, Result};

use sqlx::Row;

use crate::permissions::ACCOUNT_READ;
use crate::service::account::{COLUMNS, from_row};
use crate::{Account, AccountId, AccountKind, AccountStatus, Identity, sql};

/// What a list of accounts keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountFilter {
    /// Words found in the username or the email.
    pub words: Option<String>,
    /// The accounts the words find elsewhere, such as by the name of their profile, kept beside those.
    pub named: Vec<AccountId>,
    /// Only the accounts in this status; without one, every account but the deleted ones, whose tombstones are no one.
    pub status: Option<AccountStatus>,
    /// Only the accounts of this kind.
    pub kind: Option<AccountKind>,
    /// Only these accounts, such as the members of a group to show by name.
    pub ids: Option<Vec<AccountId>>,
}

/// A pattern of `ilike` that finds words as they are written, whatever they hold.
#[must_use]
pub fn containing(words: &str) -> String {
    let escaped = words
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

impl Identity {
    /// The usernames of accounts, or their email when they have none, or the pseudonym of a deleted one, in one read: for a module that already
    /// decided the caller sees these people, such as the participants of a course.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn usernames(&self, ids: &[AccountId]) -> Result<std::collections::HashMap<AccountId, String>> {
        let rows = sqlx::query(sql(format!(
            "select id, coalesce(username, email, pseudonym, '') as name from {} where id = any($1)",
            self.table("account")
        )))
        .bind(ids.iter().map(AccountId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(rows
            .iter()
            .map(|r| (AccountId::from_uuid(r.get("id")), r.get("name")))
            .collect())
    }

    /// The names accounts sign in with and their status, in one read, without the deleted ones: for a module that
    /// already decided the caller sees these people, such as those who hold a role.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn standing_of(
        &self,
        ids: &[AccountId],
    ) -> Result<std::collections::HashMap<AccountId, (Option<String>, AccountStatus)>> {
        let rows = sqlx::query(sql(format!(
            "select id, username, status from {} where id = any($1) and status <> 'deleted'",
            self.table("account")
        )))
        .bind(ids.iter().map(AccountId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        rows.iter()
            .map(|r| {
                let status = r.get::<String, _>("status").parse()?;
                Ok((AccountId::from_uuid(r.get("id")), (r.get("username"), status)))
            })
            .collect()
    }

    /// The accounts, among those given, that were deleted and are only a tombstone: for the lists of people of other
    /// modules, which leave them out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn deleted_among(&self, ids: &[AccountId]) -> Result<std::collections::HashSet<AccountId>> {
        let found: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where id = any($1) and status = 'deleted'",
            self.table("account")
        )))
        .bind(ids.iter().map(AccountId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(found.into_iter().map(AccountId::from_uuid).collect())
    }

    /// A page of the accounts of a campus, newest first, that a filter keeps.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `identity.account.read` in the campus, `validation`
    /// (`common.page_invalid`) for a cursor of another list.
    pub async fn accounts(
        &self,
        actor: &Actor,
        campus: ScopeId,
        filter: &AccountFilter,
        page: &PageRequest,
    ) -> Result<Page<Account>> {
        self.access.require(actor, ACCOUNT_READ, campus).await?;
        let after = page
            .after()
            .map(|c| uuid::Uuid::from_slice(c.as_bytes()))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let words = filter
            .words
            .as_deref()
            .filter(|w| !w.trim().is_empty())
            .map(containing);
        let rows = sqlx::query(sql(format!(
            "select {COLUMNS} from {} where campus_id = $1
               and ($2::uuid is null or id < $2)
               and ($3::text is null or username ilike $3 or email ilike $3 or id = any($8))
               and (status = $4 or ($4::text is null and status <> 'deleted'))
               and ($5::text is null or kind = $5)
               and ($7::uuid[] is null or id = any($7))
             order by id desc limit $6",
            self.table("account")
        )))
        .bind(campus.as_uuid())
        .bind(after)
        .bind(words)
        .bind(filter.status.map(AccountStatus::as_str))
        .bind(filter.kind.map(AccountKind::as_str))
        .bind(i64::from(page.limit()) + 1)
        .bind(
            filter
                .ids
                .as_ref()
                .map(|ids| ids.iter().map(AccountId::as_uuid).collect::<Vec<_>>()),
        )
        .bind(filter.named.iter().map(AccountId::as_uuid).collect::<Vec<_>>())
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        let mut items = rows.iter().map(from_row).collect::<Result<Vec<_>>>()?;
        let next = (items.len() > limit).then(|| {
            items.truncate(limit);
            Cursor::from_bytes(
                items
                    .last()
                    .map_or_else(Vec::new, |a| a.id.as_uuid().as_bytes().to_vec()),
            )
        });
        Ok(Page { items, next })
    }
}

impl Identity {
    /// The people of a campus who may sign in, among some accounts or with a username that holds some words, and only
    /// those `within` a set when it is given, the ones asked for before those a username finds: for a module that
    /// already decided whom the caller may look for. Never by email, which a search would reveal.
    ///
    /// # Errors
    ///
    /// `unavailable` when the database fails.
    pub async fn active_people(
        &self,
        campus: ScopeId,
        words: Option<&str>,
        among: &[AccountId],
        within: Option<&[AccountId]>,
        limit: u32,
    ) -> Result<Vec<AccountId>> {
        let words = words.filter(|w| !w.trim().is_empty()).map(containing);
        let ids: Vec<uuid::Uuid> = sqlx::query_scalar(sql(format!(
            "select id from {} where campus_id = $1 and status = 'active' and kind = 'person'
               and (id = any($2) or ($3::text is not null and username ilike $3))
               and ($5::uuid[] is null or id = any($5))
             order by (id = any($2)) desc, username, id limit $4",
            self.table("account")
        )))
        .bind(campus.as_uuid())
        .bind(among.iter().map(AccountId::as_uuid).collect::<Vec<_>>())
        .bind(words)
        .bind(i64::from(limit))
        .bind(within.map(|w| w.iter().map(AccountId::as_uuid).collect::<Vec<_>>()))
        .fetch_all(self.db.pool())
        .await
        .map_err(kampus_db::classify)?;
        Ok(ids.into_iter().map(AccountId::from_uuid).collect())
    }
}
