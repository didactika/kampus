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
// @package   kampus-customise
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of page templates: those a scope gives a page kind and their order, each template with its arrangement
//! and its audiences, how far it reaches and the bulk discarding of the own arrangements it reaches.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;

use super::Shared;
use crate::permissions::LAYOUT_MANAGE;
use crate::{AudienceSpec, NewTemplate, Placement, TemplateId};

/// The operations of page templates.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/scopes/{scope}/templates",
        "The page templates of a page kind a scope gives (query `page_kind`), then those of the scopes above it",
    )
    .returns::<Listed>(),
    Operation::post("/scopes/{scope}/templates", "Create a page template in a scope")
        .body::<NewTemplate>()
        .creates::<crate::Template>(),
    Operation::put(
        "/scopes/{scope}/templates/order",
        "Put the page templates of a page kind of a scope in a new order",
    )
    .body::<Order>()
    .returns::<Listed>(),
    Operation::get("/templates/{id}", "A page template with its audiences").returns::<crate::Template>(),
    Operation::put("/templates/{id}", "Rename a page template")
        .body::<Rename>()
        .returns::<crate::Template>(),
    Operation::delete(
        "/templates/{id}",
        "Delete a page template with its arrangement and its audiences",
    )
    .no_content(),
    Operation::get("/templates/{id}/layout", "The arrangement of a page template").returns::<crate::Layout>(),
    Operation::put(
        "/templates/{id}/layout",
        "Place widgets on the grid of a page template",
    )
    .body::<TemplateLayout>()
    .returns::<crate::Layout>(),
    Operation::put(
        "/templates/{id}/audiences",
        "Replace whom or what a page template reaches",
    )
    .body::<AudienceSpec>()
    .returns::<crate::Template>(),
    Operation::get(
        "/templates/{id}/reach",
        "How many people or pages a page template reaches, and how many have their own arrangement",
    )
    .returns::<crate::Reach>(),
    Operation::post(
        "/templates/{id}/apply",
        "Discard in the background the own arrangements of the pages a page template reaches",
    )
    .answers::<Applied>(202),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/scopes/{scope}/templates", get(templates).post(create_template))
        .route("/scopes/{scope}/templates/order", put(order_templates))
        .route(
            "/templates/{id}",
            get(template).put(update_template).delete(delete_template),
        )
        .route(
            "/templates/{id}/layout",
            get(template_layout).put(set_template_layout),
        )
        .route("/templates/{id}/audiences", put(set_audiences))
        .route("/templates/{id}/reach", get(reach))
        .route("/templates/{id}/apply", post(apply))
}

/// The page kind templates are listed for.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct PageKind {
    /// The page kind, such as `customise.dashboard`.
    page_kind: String,
}

/// The templates of a page kind.
#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
struct Listed {
    /// The templates of the scope in their order, then those of the scopes above it.
    items: Vec<crate::TemplateSummary>,
}

/// A new order of the templates of a page kind.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Order {
    /// The page kind.
    page_kind: String,
    /// Every template of the scope for the page kind, the first first.
    templates: Vec<TemplateId>,
}

/// A new code and new names of a template.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Rename {
    /// Its code.
    code: String,
    /// Its name in each language.
    labels: BTreeMap<String, String>,
    /// The version it was read at.
    version: i32,
}

/// An arrangement of a template.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct TemplateLayout {
    /// Its widgets, each a rectangle of cells of the grid.
    placements: Vec<Placement>,
    /// Whether it locks its arrangement over the own arrangements below its owner.
    #[serde(default)]
    locked: bool,
}

/// The job that applies a template.
#[derive(Debug, serde::Serialize, schemars::JsonSchema)]
#[schemars(rename = "AppliedTemplate")]
struct Applied {
    /// The job, which goes on in the background.
    job: uuid::Uuid,
}

/// The templates a scope gives a page kind, then those of the scopes above it.
async fn templates(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Query(kind): Query<PageKind>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, LAYOUT_MANAGE, scope).await?;
    let items = shared
        .customise()?
        .templates(actor, scope, &kind.page_kind)
        .await?;
    Ok(Json(Listed { items }).into_response())
}

/// Creates a template in a scope.
async fn create_template(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(body): Body<NewTemplate>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, LAYOUT_MANAGE, scope).await?;
    let created = shared.customise()?.create_template(actor, scope, body).await?;
    Ok((StatusCode::CREATED, Json(created)).into_response())
}

/// Puts the templates of a page kind of a scope in a new order.
async fn order_templates(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
    Body(body): Body<Order>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, LAYOUT_MANAGE, scope).await?;
    let items = shared
        .customise()?
        .order_templates(actor, scope, &body.page_kind, &body.templates)
        .await?;
    Ok(Json(Listed { items }).into_response())
}

/// The actor of an operation on a template, once its scope is known.
async fn on_template<'c>(
    shared: &Shared,
    caller: &'c Caller,
    template: &str,
) -> ApiResult<(&'c kampus_access::Actor, TemplateId)> {
    let template: TemplateId = id(template)?;
    let scope = shared.customise()?.template_scope(template).await?;
    Ok((shared.acting(caller, LAYOUT_MANAGE, scope).await?, template))
}

/// A template with its audiences.
async fn template(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    Ok(Json(shared.customise()?.template(actor, template).await?).into_response())
}

/// Renames a template.
async fn update_template(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
    Body(body): Body<Rename>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    let updated = shared
        .customise()?
        .update_template(actor, template, (&body.code, &body.labels), body.version)
        .await?;
    Ok(Json(updated).into_response())
}

/// Deletes a template.
async fn delete_template(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
) -> ApiResult<StatusCode> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    shared.customise()?.delete_template(actor, template).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The arrangement of a template.
async fn template_layout(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    Ok(Json(shared.customise()?.template_layout(actor, template).await?).into_response())
}

/// Replaces the arrangement of a template.
async fn set_template_layout(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
    Body(body): Body<TemplateLayout>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    let layout = shared
        .customise()?
        .set_template_layout(actor, template, body.placements, body.locked)
        .await?;
    Ok(Json(layout).into_response())
}

/// Replaces whom or what a template reaches.
async fn set_audiences(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
    Body(body): Body<AudienceSpec>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    Ok(Json(shared.customise()?.set_audiences(actor, template, body).await?).into_response())
}

/// How far a template reaches.
async fn reach(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    Ok(Json(shared.customise()?.reach(actor, template).await?).into_response())
}

/// Discards in the background the own arrangements a template reaches.
async fn apply(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(template): Path<String>,
) -> ApiResult<Response> {
    let (actor, template) = on_template(&shared, &caller, &template).await?;
    let job = shared.customise()?.apply_template(actor, template).await?;
    Ok((StatusCode::ACCEPTED, Json(Applied { job })).into_response())
}
