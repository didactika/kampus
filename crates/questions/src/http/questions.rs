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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The routes of the questions of a bank: their list, and each of them with its versions.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_common::{Error, Page, PageRequest};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id, if_match, with_etag};
use serde::Deserialize;

use super::Shared;
use crate::{Listed, NewQuestion, Question, QuestionFields, QuestionFilter, VersionInfo};

/// The operations of the questions.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/banks/{scope}/questions",
        "A page of the questions of a bank, those last changed first (query `limit`, `after`, `search`, `folder`, \
         `loose`, `type`, `tag`, `state`)",
    )
    .returns::<Page<Listed>>(),
    Operation::post("/banks/{scope}/questions", "Add a question to a bank")
        .body::<NewQuestion>()
        .answers::<Question>(201),
    Operation::get(
        "/{question}",
        "A question, whole, with its last version or the one of a number (query `version`)",
    )
    .returns::<Question>(),
    Operation::put(
        "/{question}",
        "Change a question: a draft is written over, and one that is ready gets another version",
    )
    .body::<QuestionFields>()
    .returns::<Question>(),
    Operation::get("/{question}/versions", "The versions of a question, the last one first")
        .returns::<Vec<VersionInfo>>(),
];

/// Which page of a list is read.
#[derive(Debug, Deserialize)]
struct Paging {
    /// How many.
    limit: Option<u32>,
    /// Where it starts.
    after: Option<String>,
}

/// Which version is read.
#[derive(Debug, Deserialize)]
struct Which {
    /// Its number; the last one without it.
    version: Option<i32>,
}

/// The routes of the questions.
pub(super) fn routes() -> Router<Arc<Shared>> {
    Router::new()
        .route("/banks/{scope}/questions", get(list).post(add))
        .route("/{question}", get(one).put(change))
        .route("/{question}/versions", get(versions))
}

/// A question with what it was read with.
fn told(question: Question) -> Response {
    let revision = question.revision;
    with_etag(Json(question), revision)
}

/// The questions of a bank.
async fn list(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Query(paging): Query<Paging>,
    Query(filter): Query<QuestionFilter>,
) -> ApiResult<Json<Page<Listed>>> {
    let page = PageRequest::new(paging.limit, paging.after.as_deref())?;
    let found = shared
        .questions()?
        .questions(&caller.actor, id(&scope)?, &filter, &page)
        .await?;
    Ok(Json(found))
}

/// Adds a question.
async fn add(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(new): Body<NewQuestion>,
) -> ApiResult<Response> {
    let made = shared
        .questions()?
        .add_question(&caller.actor, id(&scope)?, new)
        .await?;
    Ok((StatusCode::CREATED, told(made)).into_response())
}

/// The question a path names.
fn question_id(text: &str) -> Result<crate::QuestionId, Error> {
    text.parse()
        .map_err(|_| Error::not_found("questions.question_not_found"))
}

/// A question.
async fn one(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(question): Path<String>,
    Query(which): Query<Which>,
) -> ApiResult<Response> {
    let found = shared
        .questions()?
        .question(&caller.actor, question_id(&question)?, which.version)
        .await?;
    Ok(told(found))
}

/// Changes a question.
async fn change(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(question): Path<String>,
    headers: HeaderMap,
    Body(fields): Body<QuestionFields>,
) -> ApiResult<Response> {
    let read = (question_id(&question)?, if_match(&headers)?);
    let changed = shared
        .questions()?
        .change_question(&caller.actor, read, fields)
        .await?;
    Ok(told(changed))
}

/// The versions of a question.
async fn versions(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(question): Path<String>,
) -> ApiResult<Json<Vec<VersionInfo>>> {
    let found = shared
        .questions()?
        .versions(&caller.actor, question_id(&question)?)
        .await?;
    Ok(Json(found))
}
