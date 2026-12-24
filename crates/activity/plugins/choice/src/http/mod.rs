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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of the choice: what a person finds and chooses, and who chose what for whoever looks at it.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_access::PrincipalId;
use kampus_activity::people::Asked;
use kampus_common::{Error, PageRequest, Result};
use kampus_courses::GroupId;
use kampus_files::support::headers;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;
use uuid::Uuid;

use crate::{Answerers, Choice, Choices, Choosers};

/// The operations of this plugin, in the order the contract lists them.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/choices/{id}",
        "A choice as the caller finds it, by its course module: its options, what they chose and the results they may see",
    )
    .returns::<Choice>(),
    Operation::put(
        "/choices/{id}/answer",
        "Choose: the options given take the place of those chosen before, and none takes them back",
    )
    .body::<Chosen>()
    .returns::<Choice>(),
    Operation::get(
        "/choices/{id}/options/{option}/people",
        "Those who chose an option, by name, for whoever may read who they are (query `search`, `limit`, `after`)",
    )
    .returns::<Choosers>(),
    Operation::get(
        "/choices/{id}/people",
        "The people of a choice with what each chose, by name (query `search`, `group`, `answered`, `option`, `limit`, `after`)",
    )
    .returns::<Answerers>(),
    Operation::put(
        "/choices/{id}/people/answers",
        "Choose for up to 200 people, or take away what they chose with no options",
    )
    .body::<ChosenFor>()
    .no_content(),
    Operation::get("/choices/{id}/export", "Who chose what, in a CSV file").returns_media("text/csv"),
]];

/// What somebody chooses.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    /// The options; none takes back what was chosen.
    #[schemars(length(max = 100))]
    pub options: Vec<Uuid>,
}

/// What somebody chooses for others.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChosenFor {
    /// The people.
    #[schemars(length(min = 1, max = 200))]
    pub accounts: Vec<PrincipalId>,
    /// The options; none takes away what they chose.
    #[schemars(length(max = 100))]
    pub options: Vec<Uuid>,
}

/// A page of names.
#[derive(Debug, Deserialize)]
struct NamesQuery {
    /// Words of the name.
    search: Option<String>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many people at most.
    limit: Option<u32>,
}

/// A page of the people of a choice.
#[derive(Debug, Deserialize)]
struct PeopleQuery {
    /// Words of the name.
    search: Option<String>,
    /// A group they are in.
    group: Option<GroupId>,
    /// Those who chose, or those who are expected to and did not.
    answered: Option<bool>,
    /// Those who chose an option.
    option: Option<Uuid>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many people at most.
    limit: Option<u32>,
}

/// What the routes share.
struct Shared {
    /// The service of this plugin.
    choices: Option<Choices>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn choices(&self) -> Result<&Choices> {
        self.choices
            .as_ref()
            .ok_or_else(|| Error::internal("activity_choice.service_missing"))
    }
}

/// The routes of this plugin, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        choices: context.service::<Choices>().ok(),
        context: context.clone(),
    });
    Router::new()
        .route("/choices/{id}", get(read))
        .route("/choices/{id}/answer", put(answer))
        .route("/choices/{id}/options/{option}/people", get(choosers))
        .route("/choices/{id}/people", get(people))
        .route("/choices/{id}/people/answers", put(answer_for))
        .route("/choices/{id}/export", get(export))
        .with_state(shared)
}

/// The choice as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Choice>> {
    let choice = shared
        .choices()?
        .choice(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(choice))
}

/// Chooses.
async fn answer(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(chosen): Body<Chosen>,
) -> ApiResult<Json<Choice>> {
    let choice = shared
        .choices()?
        .answer(&caller.actor, id(&module)?, &chosen.options, &shared.context)
        .await?;
    Ok(Json(choice))
}

/// Those who chose an option.
async fn choosers(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, option)): Path<(String, String)>,
    Query(query): Query<NamesQuery>,
) -> ApiResult<Json<Choosers>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let option = option
        .parse()
        .map_err(|_| Error::not_found("activity_choice.option_unknown"))?;
    let found = shared
        .choices()?
        .choosers(
            &caller.actor,
            (id(&module)?, option),
            (query.search.as_deref(), &page),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// The people of a choice.
async fn people(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<PeopleQuery>,
) -> ApiResult<Json<Answerers>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let asked = Asked {
        search: query.search,
        group: query.group,
        took_part: query.answered,
    };
    let found = shared
        .choices()?
        .answerers(
            &caller.actor,
            id(&module)?,
            (asked, query.option),
            &page,
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Chooses for others.
async fn answer_for(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(chosen): Body<ChosenFor>,
) -> ApiResult<StatusCode> {
    shared
        .choices()?
        .answer_for(
            &caller.actor,
            id(&module)?,
            (&chosen.accounts, &chosen.options),
            &shared.context,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Who chose what, in a file.
async fn export(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let sheet = shared
        .choices()?
        .sheet(&caller.actor, id(&module)?, &shared.context)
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
        sheet.content,
    ))
}
