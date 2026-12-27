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

//! The routes of a bank, its folders and what is done with several of its questions at once.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;
use uuid::Uuid;

use super::{Shared, folder_id};
use crate::{Bank, Copied, Deleted, Folder, FolderFields, QuestionId, Trial, Tried};

/// The operations of a bank.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/banks/{scope}",
        "The question bank of a course or a category: its folders, its tags and the banks above it",
    )
    .returns::<Bank>(),
    Operation::post("/banks/{scope}/folders", "Add a folder")
        .body::<FolderFields>()
        .answers::<Folder>(201),
    Operation::patch(
        "/banks/{scope}/folders/{folder}",
        "Change the name of a folder and where it goes",
    )
    .body::<FolderFields>()
    .no_content(),
    Operation::delete(
        "/banks/{scope}/folders/{folder}",
        "Delete a folder; what it had goes to the one it was in",
    )
    .no_content(),
    Operation::post(
        "/banks/{scope}/move",
        "Put some questions in a folder of the bank, or in none",
    )
    .body::<Moving>()
    .no_content(),
    Operation::post(
        "/banks/{scope}/copy",
        "Copy some questions to this bank or another, with their files",
    )
    .body::<Copying>()
    .returns::<Copied>(),
    Operation::post(
        "/banks/{scope}/retire",
        "Retire some questions, which are given to nobody new, or bring them back",
    )
    .body::<Retiring>()
    .no_content(),
    Operation::post(
        "/banks/{scope}/delete",
        "Delete some questions; those an activity asks stay, and are told",
    )
    .body::<Deleting>()
    .returns::<Deleted>(),
    Operation::post(
        "/banks/{scope}/try",
        "A question as a learner would see it, graded when it is answered; nothing of it is kept",
    )
    .body::<Trial>()
    .returns::<Tried>()
    .while_viewing(),
];

/// Questions to be put in a folder.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Moving {
    /// The questions, 200 at most.
    #[schemars(length(min = 1, max = 200))]
    pub questions: Vec<QuestionId>,
    /// The folder; none without it.
    #[serde(default)]
    pub folder: Option<Uuid>,
}

/// Questions to be copied.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Copying {
    /// The questions, 200 at most.
    #[schemars(length(min = 1, max = 200))]
    pub questions: Vec<QuestionId>,
    /// The course or the category whose bank they go to.
    pub to: ScopeId,
    /// The folder of that bank; none without it.
    #[serde(default)]
    pub folder: Option<Uuid>,
}

/// Questions to be retired or brought back.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Retiring {
    /// The questions, 200 at most.
    #[schemars(length(min = 1, max = 200))]
    pub questions: Vec<QuestionId>,
    /// Whether they are retired.
    pub retired: bool,
}

/// Questions to be deleted.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Deleting {
    /// The questions, 200 at most.
    #[schemars(length(min = 1, max = 200))]
    pub questions: Vec<QuestionId>,
}

/// The routes of a bank.
pub(super) fn routes() -> Router<Arc<Shared>> {
    Router::new()
        .route("/banks/{scope}", get(bank))
        .route("/banks/{scope}/folders", post(add_folder))
        .route(
            "/banks/{scope}/folders/{folder}",
            patch(change_folder).delete(delete_folder),
        )
        .route("/banks/{scope}/move", post(move_some))
        .route("/banks/{scope}/copy", post(copy_some))
        .route("/banks/{scope}/retire", post(retire_some))
        .route("/banks/{scope}/delete", post(delete_some))
        .route("/banks/{scope}/try", post(try_one))
}

/// The bank of a place.
async fn bank(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Json<Bank>> {
    Ok(Json(shared.questions()?.bank(&caller.actor, id(&scope)?).await?))
}

/// Adds a folder.
async fn add_folder(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(fields): Body<FolderFields>,
) -> ApiResult<(StatusCode, Json<Folder>)> {
    let made = shared
        .questions()?
        .add_folder(&caller.actor, id(&scope)?, fields)
        .await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Changes a folder.
async fn change_folder(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((scope, folder)): Path<(String, String)>,
    Body(fields): Body<FolderFields>,
) -> ApiResult<StatusCode> {
    let at = (id(&scope)?, folder_id(&folder)?);
    shared
        .questions()?
        .change_folder(&caller.actor, at, fields)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes a folder.
async fn delete_folder(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((scope, folder)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    shared
        .questions()?
        .delete_folder(&caller.actor, id(&scope)?, folder_id(&folder)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Puts some questions in a folder.
async fn move_some(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(some): Body<Moving>,
) -> ApiResult<StatusCode> {
    shared
        .questions()?
        .move_questions(&caller.actor, id(&scope)?, &some.questions, some.folder)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Copies some questions.
async fn copy_some(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(some): Body<Copying>,
) -> ApiResult<Json<Copied>> {
    let between = (id(&scope)?, some.to);
    let copied = shared
        .questions()?
        .copy_questions(&caller.actor, between, &some.questions, some.folder)
        .await?;
    Ok(Json(copied))
}

/// Retires some questions, or brings them back.
async fn retire_some(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(some): Body<Retiring>,
) -> ApiResult<StatusCode> {
    shared
        .questions()?
        .retire_questions(&caller.actor, id(&scope)?, &some.questions, some.retired)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes some questions.
async fn delete_some(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(some): Body<Deleting>,
) -> ApiResult<Json<Deleted>> {
    let deleted = shared
        .questions()?
        .delete_questions(&caller.actor, id(&scope)?, &some.questions)
        .await?;
    Ok(Json(deleted))
}

/// Tries a question.
async fn try_one(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(trial): Body<Trial>,
) -> ApiResult<Json<Tried>> {
    let tried = shared
        .questions()?
        .try_question(&caller.actor, id(&scope)?, trial)
        .await?;
    Ok(Json(tried))
}
