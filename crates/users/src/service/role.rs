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

//! The people who hold a role: access keeps who holds it by the id of their account, and here they have a name.

use kampus_access::{Acting, GrantFilter, GrantId, RoleId, ScopeId};
use kampus_common::{Clock, Cursor, Error, FieldError, Page, PageRequest, Result, Timestamp};
use kampus_identity::{AccountId, AccountStatus};
use serde::Serialize;

use crate::Users;

/// Someone who holds a role in a scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct RoleMember {
    /// The grant, which is what is taken back.
    pub grant: GrantId,
    /// The account.
    pub account: AccountId,
    /// The name they show.
    pub name: String,
    /// The name they sign in with, which tells apart two people with the same name.
    pub username: Option<String>,
    /// The status of the account: the role of one that is not active counts for nothing until it is.
    pub status: AccountStatus,
    /// The module that gave the role, which is the only one to take it back; none when a person did.
    pub origin_module: Option<String>,
    /// From when they hold it.
    pub valid_from: Timestamp,
    /// Until when, when it ends.
    pub valid_until: Option<Timestamp>,
}

impl Users {
    /// A page of the people who hold a role in a scope itself, now or from a day to come, the last to receive it first.
    /// Deleted accounts and roles that ended are left out.
    ///
    /// # Errors
    ///
    /// `permission_denied` without `access.review` in the scope, `not_found` for an unknown scope, `validation`
    /// (`common.page_invalid`) for a cursor of another list.
    pub async fn role_members(
        &self,
        acting: &Acting,
        scope: ScopeId,
        role: RoleId,
        page: &PageRequest,
    ) -> Result<Page<RoleMember>> {
        let mut after = page
            .after()
            .map(|c| uuid::Uuid::from_slice(c.as_bytes()).map(GrantId::from_uuid))
            .transpose()
            .map_err(|_| {
                Error::validation("common.page_invalid", vec![FieldError::new("after", "cursor")])
            })?;
        let limit = usize::try_from(page.limit()).unwrap_or(usize::MAX);
        let now = kampus_common::SystemClock.now();
        let mut items: Vec<RoleMember> = Vec::new();
        loop {
            let filter = GrantFilter {
                role: Some(role),
                limit: Some(page.limit() + 1),
                after,
                ..GrantFilter::default()
            };
            let grants = self.access.grants_in(acting, scope, &filter).await?;
            after = grants.last().map(|g| g.id);
            let ids: Vec<AccountId> = grants.iter().map(|g| g.principal).collect();
            let (standing, mut names) = (self.identity.standing_of(&ids).await?, self.names(&ids).await?);
            let last = grants.len() <= limit;
            items.extend(
                grants
                    .into_iter()
                    .filter(|g| g.valid_until.is_none_or(|until| until > now))
                    .filter_map(|g| {
                        let (username, status) = standing.get(&g.principal)?.clone();
                        Some(RoleMember {
                            grant: g.id,
                            account: g.principal,
                            name: names.remove(&g.principal).unwrap_or_default(),
                            username,
                            status,
                            origin_module: g.origin_module,
                            valid_from: g.valid_from,
                            valid_until: g.valid_until,
                        })
                    }),
            );
            if last || items.len() > limit {
                break;
            }
        }
        let next = (items.len() > limit).then(|| {
            items.truncate(limit);
            Cursor::from_bytes(
                items
                    .last()
                    .map_or_else(Vec::new, |m| m.grant.as_uuid().as_bytes().to_vec()),
            )
        });
        Ok(Page { items, next })
    }
}
