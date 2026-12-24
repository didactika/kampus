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

//! The accounts of a campus with the names their people show, for whoever manages them.

use kampus_access::{Actor, ScopeId};
use kampus_common::{Page, PageRequest, Result};
use kampus_identity::permissions::ACCOUNT_READ;
use kampus_identity::{Account, AccountFilter};
use serde::Serialize;

use crate::Users;

/// An account with the name it shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct NamedAccount {
    /// The account.
    #[serde(flatten)]
    pub account: Account,
    /// The name of its profile, or the one it signs in with when it has none.
    pub name: String,
}

impl Users {
    /// A page of the accounts of a campus with their names, newest first, that a filter keeps. Its words are found in
    /// the name of the profile too, in any order and whatever their accents.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `identity.account.read` in the campus, `validation` (`common.page_invalid`) for a
    /// cursor of another list.
    pub async fn accounts(
        &self,
        actor: &Actor,
        campus: ScopeId,
        mut filter: AccountFilter,
        page: &PageRequest,
    ) -> Result<Page<NamedAccount>> {
        self.access.require(actor, ACCOUNT_READ, campus).await?;
        if let Some(words) = filter.words.as_deref() {
            filter.named = self
                .named_like(campus, words, filter.ids.as_deref(), u32::MAX)
                .await?;
        }
        let Page { items, next } = self.identity.accounts(actor, campus, &filter, page).await?;
        let ids: Vec<_> = items.iter().map(|account| account.id).collect();
        let mut names = self.names(&ids).await?;
        let items = items
            .into_iter()
            .map(|account| NamedAccount {
                name: names.remove(&account.id).unwrap_or_default(),
                account,
            })
            .collect();
        Ok(Page { items, next })
    }
}
