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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of the assignment: the work of whoever hands in, and that of everybody for whoever looks at it and grades.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_common::{Error, PageRequest, Result};
use kampus_courses::GroupId;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id, if_match};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;
use uuid::Uuid;

use crate::service::{Grading, Listing, Saved};
use crate::{Around, Assignment, Assignments, Reviewing, Standing, Workers};

/// The operations of this plugin, in the order the contract lists them.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/assignments/{id}",
        "An assignment as the caller finds it, by its course module: what it asks for, their work and, for whoever looks at the work of others, how everybody stands",
    )
    .returns::<Assignment>(),
    Operation::put(
        "/assignments/{id}/work",
        "Save the work of the caller and, when they say so or the assignment has no drafts, hand it in (`If-Match` with the version of their work, 0 for the first)",
    )
    .body::<Saved>()
    .returns::<Assignment>(),
    Operation::post(
        "/assignments/{id}/work/take-back",
        "Take back what the caller handed in, while it is open and nobody graded it",
    )
    .returns::<Assignment>(),
    Operation::get(
        "/assignments/{id}/submissions",
        "The people of an assignment with where the work of each stands, by name (query `search`, `group`, `standing`, `limit`, `after`)",
    )
    .returns::<Workers>(),
    Operation::get(
        "/assignments/{id}/submissions/{work}",
        "The work of a person with its grade and what happened to it; a draft they may still change is not shown",
    )
    .returns::<Reviewing>(),
    Operation::get(
        "/assignments/{id}/submissions/{work}/around",
        "What comes before and after the work of a person in the list, to go through it one by one (query `search`, `group`, `standing`)",
    )
    .returns::<Around>(),
    Operation::put(
        "/assignments/{id}/submissions/{work}/grade",
        "Grade the work of a person and say something of it, or take the grade away with nothing (`If-Match` with the version of the grade, 0 for the first)",
    )
    .body::<Grading>()
    .returns::<Reviewing>(),
    Operation::post(
        "/assignments/{id}/submissions/{work}/return",
        "Give work back to its author, who may go on with it and hand it in again",
    )
    .body::<Returned>()
    .returns::<Reviewing>(),
]];

/// What is said when work is given back.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Returned {
    /// The version of the work that was looked at, as reading it gives it.
    pub work_version: i32,
    /// What is left to do.
    #[serde(default)]
    pub note: Option<String>,
}

/// A page of the people of an assignment.
#[derive(Debug, Deserialize)]
struct SubmissionsQuery {
    /// Words of the name.
    search: Option<String>,
    /// A group they are in.
    group: Option<GroupId>,
    /// Where their work stands.
    standing: Option<Standing>,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many people at most.
    limit: Option<u32>,
}

impl SubmissionsQuery {
    /// Which people are listed.
    fn into_listing(self) -> Listing {
        Listing {
            search: self.search,
            group: self.group,
            standing: self.standing,
        }
    }
}

/// What the routes share.
struct Shared {
    /// The service of this plugin.
    assignments: Option<Assignments>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn assignments(&self) -> Result<&Assignments> {
        self.assignments
            .as_ref()
            .ok_or_else(|| Error::internal("activity_assignment.service_missing"))
    }
}

/// The routes of this plugin, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        assignments: context.service::<Assignments>().ok(),
        context: context.clone(),
    });
    Router::new()
        .route("/assignments/{id}", get(read))
        .route("/assignments/{id}/work", put(save))
        .route("/assignments/{id}/work/take-back", post(take_back))
        .route("/assignments/{id}/submissions", get(submissions))
        .route("/assignments/{id}/submissions/{work}", get(submission))
        .route("/assignments/{id}/submissions/{work}/around", get(around))
        .route("/assignments/{id}/submissions/{work}/grade", put(grade))
        .route("/assignments/{id}/submissions/{work}/return", post(give_back))
        .with_state(shared)
}

/// The key of somebody's work, from the address.
fn key(text: &str) -> Result<Uuid> {
    text.parse()
        .map_err(|_| Error::not_found("activity_assignment.person_unknown"))
}

/// The assignment as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Assignment>> {
    let found = shared
        .assignments()?
        .assignment(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// Saves the work of the caller.
async fn save(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    headers: HeaderMap,
    Body(saved): Body<Saved>,
) -> ApiResult<Json<Assignment>> {
    let version = if_match(&headers)?;
    let found = shared
        .assignments()?
        .save(&caller.actor, id(&module)?, (saved, version), &shared.context)
        .await?;
    Ok(Json(found))
}

/// Takes back what the caller handed in.
async fn take_back(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Assignment>> {
    let found = shared
        .assignments()?
        .take_back(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// The people of an assignment.
async fn submissions(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<SubmissionsQuery>,
) -> ApiResult<Json<Workers>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let found = shared
        .assignments()?
        .workers(
            &caller.actor,
            id(&module)?,
            &query.into_listing(),
            &page,
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// The work of a person.
async fn submission(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, person)): Path<(String, String)>,
) -> ApiResult<Json<Reviewing>> {
    let found = shared
        .assignments()?
        .work_of(&caller.actor, (id(&module)?, key(&person)?), &shared.context)
        .await?;
    Ok(Json(found))
}

/// What comes before and after the work of a person.
async fn around(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, person)): Path<(String, String)>,
    Query(query): Query<SubmissionsQuery>,
) -> ApiResult<Json<Around>> {
    let found = shared
        .assignments()?
        .around(
            &caller.actor,
            (id(&module)?, key(&person)?),
            &query.into_listing(),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Grades the work of a person.
async fn grade(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, person)): Path<(String, String)>,
    headers: HeaderMap,
    Body(grading): Body<Grading>,
) -> ApiResult<Json<Reviewing>> {
    let version = if_match(&headers)?;
    let found = shared
        .assignments()?
        .grade(
            &caller.actor,
            (id(&module)?, key(&person)?),
            (grading, version),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Gives the work of a person back.
async fn give_back(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, person)): Path<(String, String)>,
    Body(returned): Body<Returned>,
) -> ApiResult<Json<Reviewing>> {
    let found = shared
        .assignments()?
        .give_back(
            &caller.actor,
            (id(&module)?, key(&person)?),
            (returned.note.as_deref(), returned.work_version),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}
