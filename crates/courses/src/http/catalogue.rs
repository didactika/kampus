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

//! The routes of the catalogue: a page of the courses of a campus or a category, searched, narrowed by facets and
//! ordered in the server, and the facets, fields of a card and orders each one configures.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};

use super::Shared;
use crate::permissions::CATEGORY_MANAGE;
use crate::{Catalogue, CatalogueConfig, CatalogueConfigFields, CatalogueQuery, CategoryId};

/// The operations of the catalogue.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/campuses/{campus}/catalogue",
        "A page of the courses of a campus the caller sees, with facets counted over those that match: query `q` (every \
         word, ignoring case and accents), `category` (with its subcategories), `state`, `language` and `field.<code>` \
         (each repeated: any value of one, all of them), `sort` (an order the catalogue offers), `page` (from 1), \
         `size` (a size offered, or 0 for every course up to 500), `search` (a saved search to start from) and \
         `locale` (the reader's language)",
    )
    .returns::<Catalogue>(),
    Operation::get(
        "/categories/{id}/catalogue",
        "A page of the courses of a category and its subcategories, with the query of the catalogue of a campus",
    )
    .returns::<Catalogue>(),
    Operation::get(
        "/campuses/{campus}/catalogue/config",
        "The facets, fields of a card and orders of the catalogue of a campus, with where each list comes from",
    )
    .returns::<CatalogueConfig>(),
    Operation::put(
        "/campuses/{campus}/catalogue/config",
        "Replace the lists the campus sets for its catalogue; a list left empty is the one of the scopes above",
    )
    .body::<CatalogueConfigFields>()
    .returns::<CatalogueConfig>(),
    Operation::delete(
        "/campuses/{campus}/catalogue/config",
        "Remove the lists the campus sets, which then takes those of the scopes above",
    )
    .returns::<CatalogueConfig>(),
    Operation::get(
        "/categories/{id}/catalogue/config",
        "The facets, fields of a card and orders of the catalogue of a category, with where each list comes from",
    )
    .returns::<CatalogueConfig>(),
    Operation::put(
        "/categories/{id}/catalogue/config",
        "Replace the lists the category sets for its catalogue; a list left empty is the one of the scopes above",
    )
    .body::<CatalogueConfigFields>()
    .returns::<CatalogueConfig>(),
    Operation::delete(
        "/categories/{id}/catalogue/config",
        "Remove the lists the category sets, which then takes those of the scopes above",
    )
    .returns::<CatalogueConfig>(),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/campuses/{campus}/catalogue", get(campus_catalogue))
        .route("/categories/{id}/catalogue", get(category_catalogue))
        .route(
            "/campuses/{campus}/catalogue/config",
            get(campus_config)
                .put(set_campus_config)
                .delete(reset_campus_config),
        )
        .route(
            "/categories/{id}/catalogue/config",
            get(category_config)
                .put(set_category_config)
                .delete(reset_category_config),
        )
}

/// A page of the catalogue of a campus.
async fn campus_catalogue(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Query(pairs): Query<Vec<(String, String)>>,
) -> ApiResult<Response> {
    let campus: ScopeId = id(&campus)?;
    let query = CatalogueQuery::parse(&pairs)?;
    let catalogue = shared
        .courses()?
        .catalogue(&caller.actor, campus, None, query)
        .await?;
    Ok(Json(catalogue).into_response())
}

/// A page of the catalogue of a category.
async fn category_catalogue(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    Query(pairs): Query<Vec<(String, String)>>,
) -> ApiResult<Response> {
    let category: CategoryId = id(&category)?;
    let query = CatalogueQuery::parse(&pairs)?;
    let catalogue = shared
        .courses()?
        .catalogue(&caller.actor, caller.campus, Some(category), query)
        .await?;
    Ok(Json(catalogue).into_response())
}

/// The scope of a category.
async fn category_scope(shared: &Shared, category: &str) -> ApiResult<ScopeId> {
    Ok(shared.courses()?.category(id(category)?).await?.scope)
}

/// The configuration of the catalogue in a scope.
async fn config_in(shared: &Shared, caller: &Caller, scope: ScopeId) -> ApiResult<Response> {
    let actor = shared.acting(caller, CATEGORY_MANAGE, scope).await?;
    let config = shared.courses()?.catalogue_config(actor, scope).await?;
    Ok(Json(config).into_response())
}

/// Replaces the configuration of the catalogue in a scope.
async fn set_in(
    shared: &Shared,
    caller: &Caller,
    scope: ScopeId,
    config: CatalogueConfigFields,
) -> ApiResult<Response> {
    let actor = shared.acting(caller, CATEGORY_MANAGE, scope).await?;
    let config = shared
        .courses()?
        .set_catalogue_config(actor, scope, config)
        .await?;
    Ok(Json(config).into_response())
}

/// Removes the configuration of the catalogue in a scope.
async fn reset_in(shared: &Shared, caller: &Caller, scope: ScopeId) -> ApiResult<Response> {
    let actor = shared.acting(caller, CATEGORY_MANAGE, scope).await?;
    let config = shared.courses()?.reset_catalogue_config(actor, scope).await?;
    Ok(Json(config).into_response())
}

/// The configuration of the catalogue of a campus.
async fn campus_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
) -> ApiResult<Response> {
    config_in(&shared, &caller, id(&campus)?).await
}

/// Replaces the configuration of the catalogue of a campus.
async fn set_campus_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(config): Body<CatalogueConfigFields>,
) -> ApiResult<Response> {
    set_in(&shared, &caller, id(&campus)?, config).await
}

/// Removes the configuration of the catalogue of a campus.
async fn reset_campus_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
) -> ApiResult<Response> {
    reset_in(&shared, &caller, id(&campus)?).await
}

/// The configuration of the catalogue of a category.
async fn category_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    config_in(&shared, &caller, scope).await
}

/// Replaces the configuration of the catalogue of a category.
async fn set_category_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
    Body(config): Body<CatalogueConfigFields>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    set_in(&shared, &caller, scope, config).await
}

/// Removes the configuration of the catalogue of a category.
async fn reset_category_config(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(category): Path<String>,
) -> ApiResult<Response> {
    let scope = category_scope(&shared, &category).await?;
    reset_in(&shared, &caller, scope).await
}
