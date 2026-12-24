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
// @package   kampus-tasks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of tasks: the background work of the installation, with its failures done again, and when what repeats
//! is done.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Page, PageRequest, Result};
use kampus_module::http::{ApiResult, Authorized, Body, id, if_match, with_etag};
use kampus_module::{Operation, ServiceContext};
use serde::{Deserialize, Serialize};

use crate::permissions::JOB_MANAGE;
use crate::{Attempt, Job, JobState, JobType, Schedule, Tasks};

/// The operations of the routes.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/jobs",
        "The background work of the installation, newest first, a page at a time (query `type`, `state`, `limit`, `after`)",
    )
    .returns::<Page<Job>>(),
    Operation::get("/jobs/{job}", "A job with its attempts, oldest first").returns::<JobDetail>(),
    Operation::post("/jobs/{job}/retry", "Do a failed job again").answers::<Job>(202),
    Operation::post(
        "/jobs/{job}/cancel",
        "Cancel a job: one that waits at once, and one that runs at its next step",
    )
    .answers::<Job>(202),
    Operation::get("/job-types", "The types of jobs of the installation").returns::<Vec<JobType>>(),
    Operation::get("/schedules", "When what repeats is done, with its last and next time")
        .returns::<Vec<Schedule>>(),
    Operation::patch(
        "/schedules/{schedule}",
        "Change when a job is done, or stop doing it; `If-Match` carries its version",
    )
    .body::<ScheduleChange>()
    .returns::<Schedule>(),
    Operation::post("/schedules/{schedule}/run", "Do the job of a schedule now").answers::<Job>(202),
]];

/// The routes of tasks.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        tasks: context.service::<Tasks>().ok(),
    };
    Router::new()
        .route("/jobs", get(jobs))
        .route("/jobs/{job}", get(job))
        .route("/jobs/{job}/retry", post(retry))
        .route("/jobs/{job}/cancel", post(cancel))
        .route("/job-types", get(job_types))
        .route("/schedules", get(schedules))
        .route("/schedules/{schedule}", patch(change))
        .route("/schedules/{schedule}/run", post(run))
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    tasks: Option<Tasks>,
}

impl Shared {
    /// The service.
    fn tasks(&self) -> Result<&Tasks> {
        self.tasks
            .as_ref()
            .ok_or_else(|| Error::internal("tasks.service_missing"))
    }
}

/// Which jobs are listed.
#[derive(Debug, Deserialize)]
struct JobQuery {
    /// Their type.
    #[serde(rename = "type")]
    type_code: Option<String>,
    /// Their state.
    state: Option<JobState>,
    /// How many.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

/// A job with its attempts.
#[derive(Debug, Serialize, schemars::JsonSchema)]
struct JobDetail {
    /// The job.
    #[serde(flatten)]
    job: Job,
    /// How many times it ran and how each ended, oldest first.
    runs: Vec<Attempt>,
}

/// What changes of a schedule; what is not given stays.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ScheduleChange {
    /// When the job is done: minute, hour, day of the month, month and day of the week, as in cron.
    #[serde(default)]
    cron: Option<String>,
    /// The time zone those are read in, such as `Europe/Madrid`.
    #[serde(default)]
    time_zone: Option<String>,
    /// Whether it is done at all.
    #[serde(default)]
    enabled: Option<bool>,
}

/// The background work of the installation.
async fn jobs(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Query(query): Query<JobQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    operator.0.require_everywhere(JOB_MANAGE).await?;
    let type_code = query.type_code.as_deref().filter(|t| !t.is_empty());
    let found = shared.tasks()?.jobs(type_code, query.state, &page).await?;
    Ok(Json(found).into_response())
}

/// A job with its attempts.
async fn job(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path(job): Path<String>,
) -> ApiResult<Response> {
    operator.0.require_everywhere(JOB_MANAGE).await?;
    let (job, runs) = shared.tasks()?.job(id(&job)?).await?;
    Ok(Json(JobDetail { job, runs }).into_response())
}

/// Does a failed job again.
async fn retry(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path(job): Path<String>,
) -> ApiResult<Response> {
    let job = shared.tasks()?.retry_for(&*operator.0, id(&job)?).await?;
    Ok((StatusCode::ACCEPTED, Json(job)).into_response())
}

/// Cancels a job.
async fn cancel(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path(job): Path<String>,
) -> ApiResult<Response> {
    let job = shared.tasks()?.cancel_for(&*operator.0, id(&job)?).await?;
    Ok((StatusCode::ACCEPTED, Json(job)).into_response())
}

/// The types of jobs of the installation.
async fn job_types(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
) -> ApiResult<Response> {
    operator.0.require_everywhere(JOB_MANAGE).await?;
    Ok(Json(shared.tasks()?.job_types().await?).into_response())
}

/// When what repeats is done.
async fn schedules(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
) -> ApiResult<Response> {
    operator.0.require_everywhere(JOB_MANAGE).await?;
    Ok(Json(shared.tasks()?.schedules().await?).into_response())
}

/// Changes when a job is done.
async fn change(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path(schedule): Path<String>,
    headers: HeaderMap,
    Body(change): Body<ScheduleChange>,
) -> ApiResult<Response> {
    let version = if_match(&headers)?;
    let changed = shared
        .tasks()?
        .change_schedule_for(
            &*operator.0,
            id(&schedule)?,
            version,
            (
                change.cron.as_deref(),
                change.time_zone.as_deref(),
                change.enabled,
            ),
        )
        .await?;
    let version = changed.version;
    Ok(with_etag(Json(changed), version))
}

/// Does the job of a schedule now.
async fn run(
    State(shared): State<Shared>,
    Extension(operator): Extension<Authorized>,
    Path(schedule): Path<String>,
) -> ApiResult<Response> {
    let job = shared.tasks()?.run_now_for(&*operator.0, id(&schedule)?).await?;
    Ok((StatusCode::ACCEPTED, Json(job)).into_response())
}
