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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of the courses of the caller: a page of those they take part in, and the marks they put on one.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};

use super::Shared;
use crate::{CourseMark, MyCourses, MyCoursesQuery};

/// The operations of the courses of the caller.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/campuses/{campus}/my-courses",
        "A page of the courses of a campus the caller takes part in, with how many each view holds: query `q` (every \
         word, ignoring case and accents), `view` (`all`, `in_progress`, `future`, `past`, `starred` or `put_away`; one \
         put away is only in the last), `sort` (`name` or `newest`), `locale` (the reader's language), `limit` and \
         `after`",
    )
    .returns::<MyCourses>(),
    Operation::put(
        "/courses/{id}/my-mark",
        "Star a course the caller takes part in, or put it away in their own lists; nobody else sees it",
    )
    .body::<CourseMark>()
    .returns::<CourseMark>(),
];

/// The routes: of whoever signs in, never of an API token of theirs.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/campuses/{campus}/my-courses", get(list))
        .route("/courses/{id}/my-mark", put(mark))
        .route_layer(axum::middleware::from_fn(kampus_access::http::person_only))
}

/// A page of the courses of the caller.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Query(query): Query<MyCoursesQuery>,
) -> ApiResult<Response> {
    let courses = shared
        .courses()?
        .my_courses(&caller.actor, id(&campus)?, &query)
        .await?;
    Ok(Json(courses).into_response())
}

/// Marks a course of the caller.
async fn mark(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(course): Path<String>,
    Body(mark): Body<CourseMark>,
) -> ApiResult<Response> {
    let mark = shared
        .courses()?
        .mark_course(&caller.actor, id(&course)?, mark)
        .await?;
    Ok(Json(mark).into_response())
}
