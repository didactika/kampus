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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of plugins: the ones of the campus, taking a package, granting what it asks for, enabling, disabling and
//! removing, how they fail, and the publishers that are trusted, for whoever manages plugins; and what plugins show, in
//! [`views`], for everybody.

mod views;

use std::collections::BTreeSet;

use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Extension, Json, Router};
use kampus_common::{Error, ErrorKind, Page, PageRequest, Result};
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body as Sent, id};
use kampus_module::{Operation, ServiceContext};
use kampus_plugin_host::package::MAX_PACKAGE;
use serde::Deserialize;

use crate::model::NewPublisher;
use crate::{PluginDetail, PluginInfo, Plugins, Publisher, Recorded};

/// The operations of the routes.
pub const OPERATIONS: &[&[Operation]] = &[MANAGING, views::OPERATIONS];

/// The operations of whoever manages plugins.
const MANAGING: &[Operation] = &[
    Operation::get(
        "/installations",
        "The plugins of the campus, those it was built with and those installed, by name, a page at a time (query `limit`, `after`)",
    )
    .returns::<Page<PluginInfo>>(),
    Operation::post(
        "/packages",
        "Take a package: it is checked, and waits until what it asks for is granted",
    )
    .body_media("application/octet-stream")
    .creates::<PluginDetail>(),
    Operation::get(
        "/installations/{component}",
        "A plugin with what it was granted, what it keeps and the version that waits",
    )
    .returns::<PluginDetail>(),
    Operation::put(
        "/installations/{component}/grant",
        "Grant what the version that waits asks for, which installs it or upgrades the plugin",
    )
    .body::<GrantBody>()
    .returns::<PluginDetail>(),
    Operation::delete("/installations/{component}/waiting", "Turn down the version that waits").no_content(),
    Operation::put("/installations/{component}/enabled", "Have a plugin run again").returns::<PluginDetail>(),
    Operation::delete(
        "/installations/{component}/enabled",
        "Stop a plugin; its data stays",
    )
    .returns::<PluginDetail>(),
    Operation::delete(
        "/installations/{component}",
        "Remove a plugin with everything it keeps; the query `confirm` repeats its name",
    )
    .no_content(),
    Operation::get(
        "/installations/{component}/failures",
        "The failures of a plugin of the last days, the last one first, a page at a time (query `limit`, `after`)",
    )
    .returns::<Page<Recorded>>(),
    Operation::get("/publishers", "The publishers whose signature is trusted").returns::<Vec<Publisher>>(),
    Operation::post("/publishers", "Trust a publisher")
        .body::<NewPublisher>()
        .creates::<Publisher>(),
    Operation::delete(
        "/publishers/{publisher}",
        "Trust a publisher no more; its plugins go on",
    )
    .no_content(),
];

/// The routes of plugins.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        plugins: context.service::<Plugins>().ok(),
    };
    Router::new()
        .route("/installations", get(list))
        .route("/packages", post(upload))
        .route("/installations/{component}", get(detail).delete(remove))
        .route("/installations/{component}/grant", put(grant))
        .route("/installations/{component}/waiting", delete(discard))
        .route("/installations/{component}/enabled", put(enable).delete(disable))
        .route("/installations/{component}/failures", get(failures))
        .route("/publishers", get(publishers).post(trust))
        .route("/publishers/{publisher}", delete(distrust))
        .merge(views::routes())
        .with_state(shared)
}

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service.
    plugins: Option<Plugins>,
}

impl Shared {
    /// The service.
    fn plugins(&self) -> Result<&Plugins> {
        self.plugins
            .as_ref()
            .ok_or_else(|| Error::internal("plugins.service_missing"))
    }
}

/// Where a page starts.
#[derive(Debug, Deserialize)]
struct PageQuery {
    /// How many.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

/// The confirmation of a removal.
#[derive(Debug, Deserialize)]
struct RemoveQuery {
    /// The name of the plugin in the campus.
    #[serde(default)]
    confirm: String,
}

/// What is granted.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct GrantBody {
    /// The digest of the package that was looked at.
    digest: String,
    /// Everything it asks for.
    capabilities: BTreeSet<String>,
}

/// The plugins of the campus.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(query): Query<PageQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    Ok(Json(shared.plugins()?.plugins(&caller.actor, &page).await?).into_response())
}

/// Takes a package.
async fn upload(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    package: Body,
) -> ApiResult<Response> {
    let plugins = shared.plugins()?;
    plugins.require_manager(&caller.actor).await?;
    let package = to_bytes(package, MAX_PACKAGE)
        .await
        .map_err(|_| Error::new(ErrorKind::TooLarge, "plugins.package_too_large"))?;
    let taken = plugins.upload(&caller.actor, package.to_vec()).await?;
    Ok((StatusCode::CREATED, Json(taken)).into_response())
}

/// A plugin.
async fn detail(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.plugins()?.plugin(&caller.actor, &component).await?).into_response())
}

/// Grants what a version asks for.
async fn grant(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
    Sent(body): Sent<GrantBody>,
) -> ApiResult<Response> {
    let installed = shared
        .plugins()?
        .grant(&caller.as_acting(), &component, &body.digest, &body.capabilities)
        .await?;
    Ok(Json(installed).into_response())
}

/// Turns down the version that waits.
async fn discard(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
) -> ApiResult<Response> {
    shared.plugins()?.discard(&caller.actor, &component).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// Has a plugin run again.
async fn enable(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.plugins()?.enable(&caller.actor, &component).await?).into_response())
}

/// Stops a plugin.
async fn disable(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
) -> ApiResult<Response> {
    Ok(Json(shared.plugins()?.disable(&caller.actor, &component).await?).into_response())
}

/// Removes a plugin.
async fn remove(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
    Query(query): Query<RemoveQuery>,
) -> ApiResult<Response> {
    shared
        .plugins()?
        .remove(&caller.as_acting(), &component, &query.confirm)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// The failures of a plugin.
async fn failures(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(component): Path<String>,
    Query(query): Query<PageQuery>,
) -> ApiResult<Response> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let found = shared
        .plugins()?
        .failures(&caller.actor, &component, &page)
        .await?;
    Ok(Json(found).into_response())
}

/// The publishers that are trusted.
async fn publishers(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
) -> ApiResult<Response> {
    Ok(Json(shared.plugins()?.publishers(&caller.actor).await?).into_response())
}

/// Trusts a publisher.
async fn trust(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Sent(new): Sent<NewPublisher>,
) -> ApiResult<Response> {
    let added = shared.plugins()?.trust(&caller.as_acting(), new).await?;
    Ok((StatusCode::CREATED, Json(added)).into_response())
}

/// Trusts a publisher no more.
async fn distrust(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(publisher): Path<String>,
) -> ApiResult<Response> {
    shared.plugins()?.distrust(&caller.actor, id(&publisher)?).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
