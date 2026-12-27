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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of the reports that are sent: those the caller arranged in a place, and whom one may be sent to.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;

use super::Shared;
use crate::permissions::EXPORT;
use crate::service::schedule::Arrangement;

/// The operations of the reports that are sent.
pub(super) const SCHEDULES: &[Operation] = &[
    Operation::get(
        "/scopes/{scope}/schedules",
        "The reports the caller has sent in a campus or a course, the next to be sent first",
    )
    .returns::<Vec<crate::Schedule>>(),
    Operation::post(
        "/scopes/{scope}/reports/{code}/schedules",
        "Have a report sent each week or each month to people who may read it, each with their own rights",
    )
    .body::<Arrangement>()
    .answers::<crate::Schedule>(201),
    Operation::get(
        "/scopes/{scope}/reports/{code}/readers",
        "Those a report may be sent to, by name, twenty at most (query `search`)",
    )
    .returns::<Vec<crate::Reader>>(),
    Operation::put(
        "/scopes/{scope}/schedules/{schedule}",
        "Change how often a report is sent, to whom or what it is narrowed by",
    )
    .body::<Arrangement>()
    .returns::<crate::Schedule>(),
    Operation::delete("/scopes/{scope}/schedules/{schedule}", "Stop sending a report").no_content(),
];

/// The routes of the reports that are sent.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/scopes/{scope}/schedules", get(list))
        .route("/scopes/{scope}/reports/{code}/schedules", post(arrange))
        .route("/scopes/{scope}/reports/{code}/readers", get(readers))
        .route("/scopes/{scope}/schedules/{schedule}", put(change).delete(remove))
}

/// Words of a name.
#[derive(Debug, Deserialize)]
struct Words {
    /// The words.
    search: Option<String>,
}

/// The reports the caller has sent.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let mine = shared
        .reports()?
        .schedules(caller.signed_in()?, id(&scope)?)
        .await?;
    Ok(Json(mine).into_response())
}

/// Whom a report may be sent to.
async fn readers(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
    Query(words): Query<Words>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = caller.acting(shared.identity()?, EXPORT, scope).await?;
    let found = shared
        .reports()?
        .readers(actor, (scope, &code), words.search.as_deref())
        .await?;
    Ok(Json(found).into_response())
}

/// Has a report sent.
async fn arrange(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
    Body(made): Body<Arrangement>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = caller.acting(shared.identity()?, EXPORT, scope).await?;
    let arranged = shared.reports()?.arrange(actor, (scope, &code), &made).await?;
    Ok((StatusCode::CREATED, Json(arranged)).into_response())
}

/// Changes a report that is sent.
async fn change(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, schedule)): Path<(String, String)>,
    Body(made): Body<Arrangement>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = caller.acting(shared.identity()?, EXPORT, scope).await?;
    let changed = shared
        .reports()?
        .rearrange(actor, (scope, id(&schedule)?), &made)
        .await?;
    Ok(Json(changed).into_response())
}

/// Stops sending a report.
async fn remove(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, schedule)): Path<(String, String)>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = caller.acting(shared.identity()?, EXPORT, scope).await?;
    shared
        .reports()?
        .stop_sending(actor, (scope, id(&schedule)?))
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
