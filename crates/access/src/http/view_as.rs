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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Seeing a scope as a role: the roles it may be seen as, what the session of the browser sees so now, and its start
//! and end.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;

use super::Shared;
use crate::{Acting, RoleId, ViewAs, ViewAsRole};

/// The operations of seeing as a role.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/view-as",
        "What the session of the browser sees as another role now; not found when it sees nothing so",
    )
    .returns::<ViewAs>(),
    Operation::get(
        "/scopes/{scope}/view-as",
        "The roles the caller may see a scope as; none for whoever may not",
    )
    .returns::<Vec<ViewAsRole>>(),
    Operation::post(
        "/scopes/{scope}/view-as",
        "See a scope and everything below it as a role: the session of the browser only reads, and only what the role reads there, until it leaves, an hour goes by or it ends",
    )
    .body::<StartViewAs>()
    .creates::<ViewAs>(),
    Operation::delete("/scopes/{scope}/view-as", "Stop seeing a scope as a role")
        .no_content()
        .while_viewing(),
];

/// The routes of seeing as a role.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/view-as", get(current))
        .route("/scopes/{scope}/view-as", get(choices).post(start).delete(end))
}

/// The role to see a scope as.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct StartViewAs {
    /// The role.
    role: RoleId,
}

/// What the session sees as another role.
async fn current(State(shared): State<Shared>, Extension(acting): Extension<Acting>) -> ApiResult<Response> {
    Ok(Json(shared.access()?.view_as(&acting).await?).into_response())
}

/// The roles a scope may be seen as.
async fn choices(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let found = shared.access()?.view_as_roles(&acting.actor, id(&scope)?).await?;
    Ok(Json(found).into_response())
}

/// Starts seeing a scope as a role.
async fn start(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
    Body(body): Body<StartViewAs>,
) -> ApiResult<Response> {
    let started = shared
        .access()?
        .start_view_as(&acting, id(&scope)?, body.role)
        .await?;
    Ok((StatusCode::CREATED, Json(started)).into_response())
}

/// Stops seeing a scope as a role.
async fn end(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
) -> ApiResult<StatusCode> {
    shared.access()?.end_view_as(&acting, id(&scope)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
