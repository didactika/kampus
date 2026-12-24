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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Reading a survey and answering it.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;

use super::Shared;
use crate::{Answer, Survey};

/// The operations of answering.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/surveys/{id}",
        "A survey as the caller finds it, by its course module: its questions, what they wrote or answered and what they may do",
    )
    .returns::<Survey>(),
    Operation::put(
        "/surveys/{id}/draft",
        "Keep what is written so far, without sending it",
    )
    .body::<Given>()
    .no_content(),
    Operation::post(
        "/surveys/{id}/responses",
        "Send the answers; where they may be changed, they take the place of those sent before",
    )
    .body::<Given>()
    .returns::<Survey>(),
];

/// What somebody answers.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Given {
    /// An answer for each question that has one.
    #[schemars(length(max = 200))]
    pub answers: Vec<Answer>,
}

/// The routes of answering.
pub(super) fn routes() -> Router<Arc<Shared>> {
    Router::new()
        .route("/surveys/{id}", get(read))
        .route("/surveys/{id}/draft", put(keep))
        .route("/surveys/{id}/responses", post(respond))
}

/// The survey as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Survey>> {
    let survey = shared
        .surveys()?
        .survey(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(survey))
}

/// Keeps what is written.
async fn keep(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(given): Body<Given>,
) -> ApiResult<StatusCode> {
    shared
        .surveys()?
        .keep_draft(&caller.actor, id(&module)?, &given.answers, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Sends the answers.
async fn respond(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(given): Body<Given>,
) -> ApiResult<Json<Survey>> {
    let survey = shared
        .surveys()?
        .respond(&caller.actor, id(&module)?, &given.answers, &shared.context)
        .await?;
    Ok(Json(survey))
}
