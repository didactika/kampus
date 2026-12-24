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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes that tell where a scope is, for what names things only by their scope, such as the audit log.

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::{Error, FieldError};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, id};
use serde::Deserialize;

use super::Shared;
use crate::Whereabouts;

/// The operations of whereabouts.
pub(super) const OPERATIONS: &[Operation] = &[Operation::get(
    "/whereabouts",
    "The course or the category each of some scopes is in, of those the caller sees (query `scopes`, separated by commas, at most 200)",
)
.returns::<Vec<Whereabouts>>()];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/whereabouts", get(whereabouts))
}

/// The most scopes asked for at once.
const MOST: usize = 200;

/// The scopes asked for.
#[derive(Debug, Deserialize)]
struct Asked {
    /// The scopes, separated by commas.
    #[serde(default)]
    scopes: String,
}

/// The course or the category each of some scopes is in.
async fn whereabouts(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    let scopes = asked
        .scopes
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(id)
        .collect::<ApiResult<Vec<ScopeId>>>()?;
    if scopes.len() > MOST {
        return Err(Error::validation(
            "courses.too_many_scopes",
            vec![FieldError::new("scopes", "at_most_200")],
        )
        .into());
    }
    let found = shared.courses()?.whereabouts(&caller.actor, &scopes).await?;
    Ok(Json(found).into_response())
}
