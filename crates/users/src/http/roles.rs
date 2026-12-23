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

//! The routes of the people who hold a role.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::Acting;
use kampus_common::{Page, PageRequest};
use kampus_module::Operation;
use kampus_module::http::{ApiResult, id};
use serde::Deserialize;

use super::Shared;
use crate::RoleMember;

/// The operations of the people who hold a role.
pub(super) const OPERATIONS: &[Operation] = &[Operation::get(
    "/scopes/{scope}/roles/{role}/members",
    "The people who hold a role in a scope, with their names, the last to receive it first, a page at a time (query `limit`, `after`)",
)
.returns::<Page<RoleMember>>()];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/scopes/{scope}/roles/{role}/members", get(members))
}

/// A page of the people.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct PageQuery {
    /// How many people the page holds.
    #[serde(default)]
    limit: Option<u32>,
    /// The cursor of the page before.
    #[serde(default)]
    after: Option<String>,
}

/// The people who hold a role in a scope.
async fn members(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path((scope, role)): Path<(String, String)>,
    Query(query): Query<PageQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let members = shared
        .users()?
        .role_members(&acting, id(&scope)?, id(&role)?, &page)
        .await?;
    Ok(Json(members).into_response())
}
