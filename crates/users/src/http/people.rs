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

//! The accounts of a campus with the names their people show.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::{Page, PageRequest};
use kampus_identity::http::Caller;
use kampus_identity::http::ids_of;
use kampus_identity::permissions::ACCOUNT_READ;
use kampus_identity::{AccountFilter, AccountKind, AccountStatus};
use kampus_module::Operation;
use kampus_module::http::{ApiResult, id};
use serde::Deserialize;

use super::Shared;
use crate::NamedAccount;

/// The operation of the accounts with their names.
pub(super) const OPERATIONS: &[Operation] = &[Operation::get(
    "/campuses/{campus}/accounts",
    "The accounts of a campus with the names they show, newest first, a page at a time (query `q`, `status`, `kind`, `ids`, `limit`, `after`); deleted ones only with `status=deleted`",
)
.returns::<Page<NamedAccount>>()];

/// The route of the accounts with their names.
pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/campuses/{campus}/accounts", get(list))
}

/// What the list is asked.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ListQuery {
    /// Words found in the name, the username or the email.
    #[serde(default)]
    q: Option<String>,
    /// Only the accounts in this status; without it, every account but the deleted ones.
    #[serde(default)]
    status: Option<AccountStatus>,
    /// Only the accounts of this kind.
    #[serde(default)]
    kind: Option<AccountKind>,
    /// Only these accounts, by id, separated by commas; at most 200.
    #[serde(default)]
    ids: Option<String>,
    /// How many accounts the page holds.
    #[serde(default)]
    limit: Option<u32>,
    /// The cursor of the page before.
    #[serde(default)]
    after: Option<String>,
}

/// A page of the accounts.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Query(query): Query<ListQuery>,
) -> ApiResult<Response> {
    let campus: ScopeId = id(&campus)?;
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let actor = caller.acting(shared.identity()?, ACCOUNT_READ, campus).await?;
    let filter = AccountFilter {
        words: query.q,
        named: Vec::new(),
        status: query.status,
        kind: query.kind,
        ids: ids_of(query.ids.as_deref())?,
    };
    Ok(Json(shared.users()?.accounts(actor, campus, filter, &page).await?).into_response())
}
