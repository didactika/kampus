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

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, header};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_common::{Error, PageRequest, Result};
use kampus_courses::GroupId;
use kampus_files::support::headers;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id, if_match};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;
use uuid::Uuid;

use crate::service::{Decimals, Grading, Listing, NewDates, Quick, Saved};
use crate::{Around, Assignment, Assignments, Order, Outcome, Preview, Reviewing, Standing, Workers};

/// The most bytes of a sheet of grades, which has room for some tens of thousands of people.
const MAX_SHEET: usize = 8 * 1024 * 1024;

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
        "The people of an assignment with where the work of each stands, by name or, with `order=handed_in`, by when they handed in (query `search`, `group`, `standing`, `order`, `limit`, `after`)",
    )
    .returns::<Workers>(),
    Operation::post(
        "/assignments/{id}/submissions/grades",
        "Grade the work of several people at once, each with a grade by itself; what was said of their work stays, one that cannot be kept stops no other, and each tells what became of it",
    )
    .body::<Several>()
    .returns::<Vec<Outcome>>(),
    Operation::get(
        "/assignments/{id}/submissions/sheet",
        "The people of the list, all of them, with their grades in a CSV file (query `search`, `group`, `standing`, `order` and, for spreadsheets that write `7,5`, `decimals=comma`)",
    )
    .returns_media("text/csv"),
    Operation::post(
        "/assignments/{id}/submissions/sheet",
        "What a sheet of grades would change, by its columns `id` and `grade`; nothing changes until those grades are given",
    )
    .body::<Sent>()
    .returns::<Preview>(),
    Operation::get(
        "/assignments/{id}/submissions/archive",
        "The work of the people of the list, all of them, in a ZIP file with a folder for each (query `search`, `group`, `standing`, `order`)",
    )
    .returns_media("application/zip"),
    Operation::get(
        "/assignments/{id}/submissions/{work}",
        "The work of a person with its grade and what happened to it; a draft they may still change is not shown",
    )
    .returns::<Reviewing>(),
    Operation::get(
        "/assignments/{id}/submissions/{work}/around",
        "What comes before and after the work of a person in the list, to go through it one by one (query `search`, `group`, `standing`, `order`)",
    )
    .returns::<Around>(),
    Operation::put(
        "/assignments/{id}/submissions/{work}/grade",
        "Grade the work of a person and say something of it, or take the grade away with nothing (`If-Match` with the version of the grade, 0 for the first)",
    )
    .body::<Grading>()
    .returns::<Reviewing>(),
    Operation::put(
        "/assignments/{id}/submissions/{work}/dates",
        "Give a person other dates than the assignment, close it for them, or leave them those of the assignment again (`If-Match` with the version of their dates, 0 without any)",
    )
    .body::<NewDates>()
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

/// The grades of several people.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Several {
    /// The grades.
    #[schemars(length(max = 100))]
    pub grades: Vec<Quick>,
}

/// A sheet of grades as it was sent.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sent {
    /// The CSV file, as text.
    pub sheet: String,
}

/// How the numbers of a sheet are asked for.
#[derive(Debug, Deserialize)]
struct SheetQuery {
    /// How its numbers are written.
    #[serde(default)]
    decimals: Decimals,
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
    /// Their order.
    #[serde(default)]
    order: Order,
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
            order: self.order,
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
        .route("/assignments/{id}/submissions/grades", post(grade_several))
        .route(
            "/assignments/{id}/submissions/sheet",
            get(sheet).post(preview).layer(DefaultBodyLimit::max(MAX_SHEET)),
        )
        .route("/assignments/{id}/submissions/archive", get(archive))
        .route("/assignments/{id}/submissions/{work}", get(submission))
        .route("/assignments/{id}/submissions/{work}/around", get(around))
        .route("/assignments/{id}/submissions/{work}/grade", put(grade))
        .route("/assignments/{id}/submissions/{work}/dates", put(set_dates))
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

/// Grades the work of several people.
async fn grade_several(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(several): Body<Several>,
) -> ApiResult<Json<Vec<Outcome>>> {
    let kept = shared
        .assignments()?
        .grade_several(&caller.actor, id(&module)?, &several.grades, &shared.context)
        .await?;
    Ok(Json(kept))
}

/// The people of an assignment with their grades, in a sheet.
async fn sheet(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<SubmissionsQuery>,
    Query(SheetQuery { decimals }): Query<SheetQuery>,
) -> ApiResult<impl IntoResponse> {
    let sheet = shared
        .assignments()?
        .sheet(
            &caller.actor,
            id(&module)?,
            (&query.into_listing(), decimals),
            &shared.context,
        )
        .await?;
    Ok((file("text/csv; charset=utf-8", &sheet.name), sheet.text))
}

/// What a sheet of grades would change.
async fn preview(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(sent): Body<Sent>,
) -> ApiResult<Json<Preview>> {
    let preview = shared
        .assignments()?
        .preview(&caller.actor, id(&module)?, &sent.sheet, &shared.context)
        .await?;
    Ok(Json(preview))
}

/// The work of the people of an assignment, sent as it is made.
async fn archive(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<SubmissionsQuery>,
) -> ApiResult<impl IntoResponse> {
    let download = shared
        .assignments()?
        .archive(
            &caller.actor,
            id(&module)?,
            &query.into_listing(),
            &shared.context,
        )
        .await?;
    Ok((
        file("application/zip", &download.name),
        axum::body::Body::from_stream(download.content),
    ))
}

/// The headers of a file to be kept with a name.
fn file(media_type: &str, name: &str) -> [(header::HeaderName, String); 3] {
    [
        (header::CONTENT_TYPE, media_type.to_owned()),
        (header::CONTENT_DISPOSITION, headers::attachment(name)),
        (header::CACHE_CONTROL, "private, no-store".to_owned()),
    ]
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

/// Gives a person other dates.
async fn set_dates(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, person)): Path<(String, String)>,
    headers: HeaderMap,
    Body(dates): Body<NewDates>,
) -> ApiResult<Json<Reviewing>> {
    let version = if_match(&headers)?;
    let found = shared
        .assignments()?
        .set_dates(
            &caller.actor,
            (id(&module)?, key(&person)?),
            (dates, version),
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
