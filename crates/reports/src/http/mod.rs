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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of reports: those somebody may read in a campus or a course, a page of one, and the files they asked
//! for.

mod schedules;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::{Day, Error, PageRequest, Result};
use kampus_identity::Identity;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id};
use kampus_module::{Operation, ReportChoices, ReportPage, ServiceContext};
use serde::Deserialize;
use uuid::Uuid;

use crate::Reports;
use crate::permissions::EXPORT;

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[REPORTS, schedules::SCHEDULES];

/// The operations of reports.
const REPORTS: &[Operation] = &[
    Operation::get(
        "/scopes/{scope}/reports",
        "The reports the caller may read in a campus or a course, each with what it may be narrowed by and its columns",
    )
    .returns::<crate::Offered>(),
    Operation::get(
        "/scopes/{scope}/reports/{code}",
        "A page of a report as the caller may read it (query `limit`, `after`, and what the report takes among `search`, \
         `from`, `to`, `days`, `group`, `activity` and `show`)",
    )
    .returns::<ReportPage>(),
    Operation::post(
        "/scopes/{scope}/reports/{code}/exports",
        "Ask for a report in a file, written in the background with what the caller may read then",
    )
    .body::<ReportChoices>()
    .answers::<crate::Export>(202),
    Operation::post(
        "/scopes/{scope}/reports/{code}/messages",
        "Write the same to everybody a report tells of now, each in their own conversation with the caller; whoever they \
         may not write to is left out and counted",
    )
    .body::<MessageBody>()
    .returns::<kampus_notify::service::many::Written>(),
    Operation::get(
        "/scopes/{scope}/exports",
        "The files the caller asked for in a campus or a course, the latest first",
    )
    .returns::<Vec<crate::Export>>(),
];

/// The routes of reports.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        reports: context.service::<Reports>().ok(),
        identity: context.service::<Identity>().ok(),
        services: context.clone(),
    };
    Router::new()
        .route("/scopes/{scope}/reports", get(offered))
        .route("/scopes/{scope}/reports/{code}", get(read))
        .route("/scopes/{scope}/reports/{code}/exports", post(request_export))
        .route("/scopes/{scope}/reports/{code}/messages", post(write))
        .route("/scopes/{scope}/exports", get(exports))
        .merge(schedules::routes())
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    reports: Option<Reports>,
    /// Identity, for the permissions API tokens carry.
    identity: Option<Identity>,
    /// The services of the process, which the reports read with.
    services: ServiceContext,
}

impl Shared {
    /// The service.
    fn reports(&self) -> Result<&Reports> {
        self.reports
            .as_ref()
            .ok_or_else(|| Error::internal("reports.service_missing"))
    }

    /// Identity.
    fn identity(&self) -> Result<&Identity> {
        self.identity
            .as_ref()
            .ok_or_else(|| Error::internal("reports.identity_missing"))
    }
}

/// What a page of a report is asked with.
#[derive(Debug, Deserialize)]
struct Asked {
    /// How many rows.
    limit: Option<u32>,
    /// Where it starts.
    after: Option<String>,
    /// Words of a name.
    search: Option<String>,
    /// The first day.
    from: Option<Day>,
    /// The last day.
    to: Option<Day>,
    /// How many days must have gone by.
    days: Option<u16>,
    /// A group.
    group: Option<Uuid>,
    /// An activity.
    activity: Option<Uuid>,
    /// Which rows are shown.
    show: Option<String>,
}

/// A message to the people of a report.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "MessageToReport")]
struct MessageBody {
    /// What the report is narrowed by.
    #[serde(default)]
    choices: ReportChoices,
    /// The message, in rich text.
    body: String,
}

/// The reports the caller may read.
async fn offered(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let offered = shared
        .reports()?
        .offered(caller.signed_in()?, id(&scope)?)
        .await?;
    Ok(Json(offered).into_response())
}

/// A page of a report.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    let page = PageRequest::new(asked.limit, asked.after.as_deref())?;
    let choices = ReportChoices {
        search: asked.search,
        from: asked.from,
        to: asked.to,
        days: asked.days,
        group: asked.group,
        activity: asked.activity,
        show: asked.show,
    };
    let read = shared
        .reports()?
        .read(
            caller.signed_in()?,
            (id(&scope)?, &code),
            &choices,
            &page,
            &shared.services,
        )
        .await?;
    Ok(Json(read).into_response())
}

/// Asks for a report in a file.
async fn request_export(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
    Body(choices): Body<ReportChoices>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = caller.acting(shared.identity()?, EXPORT, scope).await?;
    let asked = shared
        .reports()?
        .request_export(actor, (scope, &code), &choices)
        .await?;
    Ok((StatusCode::ACCEPTED, Json(asked)).into_response())
}

/// Writes to the people of a report.
async fn write(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, code)): Path<(String, String)>,
    Body(message): Body<MessageBody>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let written = shared
        .reports()?
        .write_to(
            caller.signed_in()?,
            (scope, &code),
            (&message.choices, &message.body),
            &shared.services,
        )
        .await?;
    Ok(Json(written).into_response())
}

/// The files the caller asked for.
async fn exports(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let mine = shared
        .reports()?
        .exports(caller.signed_in()?, id(&scope)?)
        .await?;
    Ok(Json(mine).into_response())
}
