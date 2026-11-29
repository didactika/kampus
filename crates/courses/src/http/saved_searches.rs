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

//! The routes of saved searches: the named queries of the catalogue a campus or a category offers.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id, if_match, with_etag};
use serde::Deserialize;

use super::{Shared, hidden};
use crate::permissions::CATEGORY_MANAGE;
use crate::{SavedSearch, SavedSearchFields, SavedSearchId};

/// The operations of saved searches.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/campuses/{campus}/saved-searches",
        "The saved searches of the catalogue of a campus, in their order",
    )
    .returns::<Vec<SavedSearch>>(),
    Operation::post(
        "/campuses/{campus}/saved-searches",
        "Add a saved search to the catalogue of a campus, after its others",
    )
    .body::<SavedSearchFields>()
    .creates::<SavedSearch>(),
    Operation::put(
        "/campuses/{campus}/saved-searches/order",
        "Put the saved searches of a campus in a new order, naming each once",
    )
    .body::<Order>()
    .returns::<Vec<SavedSearch>>(),
    Operation::get(
        "/categories/{id}/saved-searches",
        "The saved searches of the catalogue of a category, those of the scopes above first",
    )
    .returns::<Vec<SavedSearch>>(),
    Operation::post(
        "/categories/{id}/saved-searches",
        "Add a saved search to the catalogue of a category, after its others",
    )
    .body::<SavedSearchFields>()
    .creates::<SavedSearch>(),
    Operation::put(
        "/categories/{id}/saved-searches/order",
        "Put the saved searches of a category in a new order, naming each once",
    )
    .body::<Order>()
    .returns::<Vec<SavedSearch>>(),
    Operation::get("/saved-searches/{id}", "A saved search, with its version as ETag")
        .returns::<SavedSearch>(),
    Operation::put("/saved-searches/{id}", "Replace a saved search")
        .body::<SavedSearchFields>()
        .returns::<SavedSearch>(),
    Operation::delete("/saved-searches/{id}", "Delete a saved search").no_content(),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route(
            "/campuses/{campus}/saved-searches",
            get(campus_searches).post(create_in_campus),
        )
        .route("/campuses/{campus}/saved-searches/order", put(order_in_campus))
        .route(
            "/categories/{id}/saved-searches",
            get(category_searches).post(create_in_category),
        )
        .route("/categories/{id}/saved-searches/order", put(order_in_category))
        .route("/saved-searches/{id}", get(read).put(update).delete(remove))
}

/// A new order of the saved searches of a scope.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Order {
    /// Every saved search of the scope, once each, in the new order.
    searches: Vec<SavedSearchId>,
}

/// The scope of a category.
async fn category_scope(shared: &Shared, category: &str) -> ApiResult<ScopeId> {
    Ok(shared.courses()?.category(id(category)?).await?.scope)
}

/// The saved searches of a scope.
async fn list_in(shared: &Shared, caller: &Caller, scope: ScopeId) -> ApiResult<Response> {
    let searches = shared.courses()?.saved_searches(&caller.actor, scope).await?;
    Ok(Json(searches).into_response())
}

/// Adds a saved search to a scope.
async fn create_in(
    shared: &Shared,
    caller: &Caller,
    scope: ScopeId,
    fields: SavedSearchFields,
) -> ApiResult<Response> {
    let actor = shared.acting(caller, CATEGORY_MANAGE, scope).await?;
    let search = shared
        .courses()?
        .create_saved_search(actor, scope, fields)
        .await?;
    let version = search.version;
    Ok(with_etag((StatusCode::CREATED, Json(search)), version))
}

/// Orders the saved searches of a scope.
async fn order_in(shared: &Shared, caller: &Caller, scope: ScopeId, order: Order) -> ApiResult<Response> {
    let actor = shared.acting(caller, CATEGORY_MANAGE, scope).await?;
    let searches = shared
        .courses()?
        .order_saved_searches(actor, scope, &order.searches)
        .await?;
    Ok(Json(searches).into_response())
}

/// The saved searches of a campus.
async fn campus_searches(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
) -> ApiResult<Response> {
    list_in(&shared, &caller, id(&campus)?).await
}

/// Adds a saved search to a campus.
async fn create_in_campus(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(fields): Body<SavedSearchFields>,
) -> ApiResult<Response> {
    create_in(&shared, &caller, id(&campus)?, fields).await
}

/// Orders the saved searches of a campus.
async fn order_in_campus(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(order): Body<Order>,
) -> ApiResult<Response> {
    order_in(&shared, &caller, id(&campus)?, order).await
}

/// The saved searches of a category.
async fn category_searches(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    list_in(&shared, &caller, scope).await
}

/// Adds a saved search to a category.
async fn create_in_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    Body(fields): Body<SavedSearchFields>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    create_in(&shared, &caller, scope, fields).await
}

/// Orders the saved searches of a category.
async fn order_in_category(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    Body(order): Body<Order>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    order_in(&shared, &caller, scope, order).await
}

/// A saved search, for whoever sees the catalogue it belongs to.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(search): Path<String>,
) -> ApiResult<Response> {
    let courses = shared.courses()?;
    let search = courses.saved_search(id(&search)?).await?;
    if !courses.sees(&caller.actor, search.scope).await? {
        return Err(hidden("courses.saved_search_not_found").into());
    }
    let version = search.version;
    Ok(with_etag(Json(search), version))
}

/// Replaces a saved search.
async fn update(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(search): Path<String>,
    headers: HeaderMap,
    Body(fields): Body<SavedSearchFields>,
) -> ApiResult<Response> {
    let courses = shared.courses()?;
    let stored = courses.saved_search(id(&search)?).await?;
    let expected = Some(if_match(&headers)?);
    let actor = shared.acting(&caller, CATEGORY_MANAGE, stored.scope).await?;
    let search = courses
        .update_saved_search(actor, stored.id, fields, expected)
        .await?;
    let version = search.version;
    Ok(with_etag(Json(search), version))
}

/// Deletes a saved search.
async fn remove(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(search): Path<String>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let courses = shared.courses()?;
    let stored = courses.saved_search(id(&search)?).await?;
    let expected = Some(if_match(&headers)?);
    let actor = shared.acting(&caller, CATEGORY_MANAGE, stored.scope).await?;
    courses.delete_saved_search(actor, stored.id, expected).await?;
    Ok(StatusCode::NO_CONTENT)
}
