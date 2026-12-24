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

//! What the answers add up to, who gave them, what each response says, and reminding those who gave none.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use kampus_access::PrincipalId;
use kampus_activity::people::Asked;
use kampus_common::{Error, PageRequest};
use kampus_courses::GroupId;
use kampus_files::support::headers;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, id};
use serde::Deserialize;

use super::Shared;
use crate::service::Picked;
use crate::{Participation, Respondents, Responses, Results, Writings};

/// The operations of what was answered.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/surveys/{id}/results",
        "What the answers add up to, or why it is not shown (query `group`)",
    )
    .returns::<Results>(),
    Operation::get(
        "/surveys/{id}/questions/{question}/texts",
        "What was written to a question, in no order (query `group`, `limit`, `after`)",
    )
    .returns::<Writings>(),
    Operation::get(
        "/surveys/{id}/participation",
        "How many people are expected to answer and how many did",
    )
    .returns::<Participation>(),
    Operation::get(
        "/surveys/{id}/people",
        "The people of a survey with names, and whether each answered (query `search`, `group`, `answered`, `limit`, `after`)",
    )
    .returns::<Respondents>(),
    Operation::get(
        "/surveys/{id}/responses",
        "The responses, each with its answers (query `group`, `account`, `limit`, `after`)",
    )
    .returns::<Responses>(),
    Operation::delete("/surveys/{id}/responses/{response}", "Take a response away").no_content(),
    Operation::get(
        "/surveys/{id}/export",
        "The responses, in a CSV file (query `group`)",
    )
    .returns_media("text/csv"),
    Operation::post(
        "/surveys/{id}/reminders",
        "Remind those who did not answer, at most once a day",
    )
    .no_content(),
];

/// The responses of a group.
#[derive(Debug, Deserialize)]
struct OfGroup {
    /// The group.
    group: Option<GroupId>,
}

/// A page of what was written.
#[derive(Debug, Deserialize)]
struct TextsQuery {
    /// Those of a group.
    group: Option<GroupId>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many at most.
    limit: Option<u32>,
}

/// A page of the people of a survey.
#[derive(Debug, Deserialize)]
struct PeopleQuery {
    /// Words of the name.
    search: Option<String>,
    /// A group they are in.
    group: Option<GroupId>,
    /// Those who answered, or those who are expected to and did not.
    answered: Option<bool>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many people at most.
    limit: Option<u32>,
}

/// A page of responses.
#[derive(Debug, Deserialize)]
struct ResponsesQuery {
    /// Those of a group.
    group: Option<GroupId>,
    /// Those of a person.
    account: Option<PrincipalId>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many at most.
    limit: Option<u32>,
}

/// The routes of what was answered.
pub(super) fn routes() -> Router<Arc<Shared>> {
    Router::new()
        .route("/surveys/{id}/results", get(results))
        .route("/surveys/{id}/questions/{question}/texts", get(texts))
        .route("/surveys/{id}/participation", get(participation))
        .route("/surveys/{id}/people", get(people))
        .route("/surveys/{id}/responses", get(responses))
        .route("/surveys/{id}/responses/{response}", delete(take_away))
        .route("/surveys/{id}/export", get(export))
        .route("/surveys/{id}/reminders", post(remind))
}

/// What the answers add up to.
async fn results(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<OfGroup>,
) -> ApiResult<Json<Results>> {
    let found = shared
        .surveys()?
        .results(&caller.actor, id(&module)?, query.group, &shared.context)
        .await?;
    Ok(Json(found))
}

/// What was written to a question.
async fn texts(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, question)): Path<(String, String)>,
    Query(query): Query<TextsQuery>,
) -> ApiResult<Json<Writings>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let question = question
        .parse()
        .map_err(|_| Error::not_found("activity_survey.question_not_found"))?;
    let found = shared
        .surveys()?
        .texts(
            &caller.actor,
            (id(&module)?, question),
            (query.group, &page),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// How many people answered.
async fn participation(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Participation>> {
    let found = shared
        .surveys()?
        .participation(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// The people of a survey with names.
async fn people(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<PeopleQuery>,
) -> ApiResult<Json<Respondents>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let asked = Asked {
        search: query.search,
        group: query.group,
        took_part: query.answered,
    };
    let found = shared
        .surveys()?
        .respondents(&caller.actor, id(&module)?, (asked, &page), &shared.context)
        .await?;
    Ok(Json(found))
}

/// A page of the responses.
async fn responses(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<ResponsesQuery>,
) -> ApiResult<Json<Responses>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let picked = Picked {
        group: query.group,
        account: query.account,
    };
    let found = shared
        .surveys()?
        .responses(&caller.actor, id(&module)?, (&picked, &page), &shared.context)
        .await?;
    Ok(Json(found))
}

/// Takes a response away.
async fn take_away(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, response)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    let response = response
        .parse()
        .map_err(|_| Error::not_found("activity_survey.response_not_found"))?;
    shared
        .surveys()?
        .delete_response(&caller.actor, (id(&module)?, response), &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The responses, in a file.
async fn export(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<OfGroup>,
) -> ApiResult<impl IntoResponse> {
    let sheet = shared
        .surveys()?
        .sheet(&caller.actor, id(&module)?, query.group, &shared.context)
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                headers::attachment(&sheet.name),
            ),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
        ],
        axum::body::Body::from_stream(sheet.content),
    ))
}

/// Reminds those who did not answer.
async fn remind(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .surveys()?
        .remind(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
