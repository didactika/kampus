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

//! The questions of a survey, and those kept to be used again.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::Error;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id, if_match};
use serde::Deserialize;
use uuid::Uuid;

use super::Shared;
use crate::{QuestionSet, Survey, Templates};

/// The operations of the questions.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/surveys/{id}/questions",
        "The questions as they are taken to another survey: without the files of its notes",
    )
    .returns::<QuestionSet>(),
    Operation::put(
        "/surveys/{id}/questions",
        "Change the questions: those given, in their order, are the ones it has",
    )
    .body::<QuestionSet>()
    .returns::<Survey>(),
    Operation::get(
        "/surveys/{id}/templates",
        "The questions kept in the course and above it, and where more may be kept",
    )
    .returns::<Templates>(),
    Operation::post(
        "/surveys/{id}/templates",
        "Keep the questions of the survey with a name, to be used again",
    )
    .body::<NewTemplate>()
    .no_content(),
    Operation::get(
        "/surveys/{id}/templates/{template}",
        "The questions of a template",
    )
    .returns::<QuestionSet>(),
    Operation::delete("/surveys/{id}/templates/{template}", "Delete a template").no_content(),
];

/// Questions to be kept.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NewTemplate {
    /// Its name.
    #[schemars(length(min = 1, max = 200))]
    pub name: String,
    /// The course or what is above it where they are kept.
    pub scope: ScopeId,
}

/// The routes of the questions.
pub(super) fn routes() -> Router<Arc<Shared>> {
    Router::new()
        .route("/surveys/{id}/questions", get(questions).put(change))
        .route("/surveys/{id}/templates", get(templates).post(keep))
        .route(
            "/surveys/{id}/templates/{template}",
            get(template).delete(take_away),
        )
}

/// The template a path names.
fn template_id(text: &str) -> Result<Uuid, Error> {
    text.parse()
        .map_err(|_| Error::not_found("activity_survey.template_not_found"))
}

/// The questions, to be taken elsewhere.
async fn questions(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<QuestionSet>> {
    let found = shared
        .surveys()?
        .questions(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// Changes the questions.
async fn change(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    headers: HeaderMap,
    Body(set): Body<QuestionSet>,
) -> ApiResult<Json<Survey>> {
    let version = if_match(&headers)?;
    let survey = shared
        .surveys()?
        .set_questions(
            &caller.actor,
            id(&module)?,
            (set.questions, version),
            &shared.context,
        )
        .await?;
    Ok(Json(survey))
}

/// The templates a survey may start from.
async fn templates(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Templates>> {
    let found = shared
        .surveys()?
        .templates(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// Keeps the questions of a survey.
async fn keep(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(new): Body<NewTemplate>,
) -> ApiResult<StatusCode> {
    shared
        .surveys()?
        .keep_template(
            &caller.actor,
            id(&module)?,
            (&new.name, new.scope),
            &shared.context,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The questions of a template.
async fn template(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, template)): Path<(String, String)>,
) -> ApiResult<Json<QuestionSet>> {
    let found = shared
        .surveys()?
        .template(
            &caller.actor,
            (id(&module)?, template_id(&template)?),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Deletes a template.
async fn take_away(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, template)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    shared
        .surveys()?
        .delete_template(
            &caller.actor,
            (id(&module)?, template_id(&template)?),
            &shared.context,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
