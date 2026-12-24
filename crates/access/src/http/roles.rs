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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The roles of a campus: what each gives every permission, and whether it asks for a second factor.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id, if_match, with_etag};
use serde::Deserialize;

use super::Shared;
use crate::permissions::ROLE_MANAGE;
use crate::{
    Access, Acting, PermissionInfo, RoleChange, RoleDifference, RoleId, RoleView, ScopeId, ScopeKind, Value,
};

/// The operations of roles.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/scopes/{scope}/abilities",
        "What the caller may do in a scope: the permissions a check there would allow",
    )
    .returns::<Vec<crate::PermissionInfo>>(),
    Operation::get(
        "/scopes/{scope}/permissions",
        "Every declared permission, with what it can expose and the lowest scope where it means something",
    )
    .returns::<Vec<PermissionInfo>>(),
    Operation::get(
        "/scopes/{scope}/roles",
        "The roles of the campus of a scope, with their values",
    )
    .returns::<Vec<RoleView>>(),
    Operation::post(
        "/scopes/{scope}/roles",
        "Create a role in a campus from a template",
    )
    .body::<NewRole>()
    .creates::<RoleView>(),
    Operation::get("/roles/{role}", "A role with its values").returns::<RoleView>(),
    Operation::patch(
        "/roles/{role}",
        "Change the name of a role, where it is granted, whom it may act on, its values or its second factor, all or nothing (`If-Match` with its version)",
    )
    .body::<RoleChange>()
    .returns::<RoleView>(),
    Operation::delete(
        "/roles/{role}",
        "Delete a role nobody holds that is not the one the campus has from its template (`If-Match` with its version)",
    )
    .no_content(),
    Operation::get(
        "/roles/{role}/template-differences",
        "What a role gives that the latest version of its template does not, and the other way round, with the version of the role in `ETag`",
    )
    .returns::<Vec<RoleDifference>>(),
    Operation::post(
        "/roles/{role}/reset",
        "Give a role back the values of the latest version of its template (`If-Match` with the version its differences were read of)",
    )
    .returns::<RoleView>(),
    Operation::put(
        "/roles/{role}/permissions/{permission}",
        "Set the value a role gives a permission; null takes it away (`If-Match` with the version of the role)",
    )
    .body::<RoleValue>()
    .returns::<RoleView>(),
    Operation::put(
        "/roles/{role}/second-factor",
        "Whether whoever holds a role must sign in with a second factor (`If-Match` with the version of the role)",
    )
    .body::<SecondFactor>()
    .returns::<RoleView>(),
];

/// The routes of roles.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/scopes/{scope}/abilities", get(abilities))
        .route("/scopes/{scope}/permissions", get(permissions))
        .route("/scopes/{scope}/roles", get(roles).post(create))
        .route("/roles/{role}", get(role).patch(change).delete(remove))
        .route("/roles/{role}/template-differences", get(differences))
        .route("/roles/{role}/reset", post(reset))
        .route("/roles/{role}/permissions/{permission}", put(set_value))
        .route("/roles/{role}/second-factor", put(second_factor))
}

/// A role to create.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct NewRole {
    /// Its short name, unique in its campus.
    short_name: String,
    /// The code of the template it starts from.
    template: String,
    /// The kinds of scope where it may be granted.
    kinds: Vec<ScopeKind>,
}

/// The value a role gives a permission.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct RoleValue {
    /// The value; absent or null takes it away, so the role does not allow it.
    #[serde(default)]
    value: Option<Value>,
}

/// Whether a role asks for a second factor.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct SecondFactor {
    /// Whether it does.
    required: bool,
}

/// The declared permissions.
async fn permissions(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let found = shared.access()?.permissions(&acting, id(&scope)?).await?;
    Ok(Json(found).into_response())
}

/// The roles of the campus of a scope.
async fn roles(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let found = shared.access()?.roles(&acting, id(&scope)?).await?;
    Ok(Json(found).into_response())
}

/// Creates a role in a campus.
async fn create(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
    Body(body): Body<NewRole>,
) -> ApiResult<Response> {
    let campus: ScopeId = id(&scope)?;
    let access = shared.access()?;
    let actor = access.acting(&acting, ROLE_MANAGE, campus).await?;
    let role = access
        .create_role(actor, campus, body.short_name.trim(), &body.template, &body.kinds)
        .await?;
    let role = access.role(&acting, role).await?;
    let version = role.version;
    Ok(with_etag((StatusCode::CREATED, Json(role)), version))
}

/// A role.
async fn role(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
) -> ApiResult<Response> {
    answer(shared.access()?, &acting, id(&role)?).await
}

/// A role with its version in `ETag`.
async fn answer(access: &Access, acting: &Acting, role: RoleId) -> ApiResult<Response> {
    let role = access.role(acting, role).await?;
    let version = role.version;
    Ok(with_etag(Json(role), version))
}

/// Makes a change of a role of the version the request names, and answers the role.
async fn change_and_answer(
    shared: &Shared,
    acting: &Acting,
    role: RoleId,
    headers: &HeaderMap,
    change: &RoleChange,
) -> ApiResult<Response> {
    let expected = Some(if_match(headers)?);
    let access = shared.access()?;
    let actor = access
        .acting(acting, ROLE_MANAGE, access.campus_of_role(role).await?)
        .await?;
    access.change_role(actor, role, expected, change).await?;
    answer(access, acting, role).await
}

/// Changes a role.
async fn change(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
    headers: HeaderMap,
    Body(change): Body<RoleChange>,
) -> ApiResult<Response> {
    change_and_answer(&shared, &acting, id(&role)?, &headers, &change).await
}

/// Deletes a role nobody holds.
async fn remove(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let role: RoleId = id(&role)?;
    let expected = Some(if_match(&headers)?);
    let access = shared.access()?;
    let actor = access
        .acting(&acting, ROLE_MANAGE, access.campus_of_role(role).await?)
        .await?;
    access.delete_role(actor, role, expected).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What differs between a role and its template.
async fn differences(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
) -> ApiResult<Response> {
    let (version, found) = shared.access()?.role_differences(&acting, id(&role)?).await?;
    Ok(with_etag(Json(found), version))
}

/// Gives a role back the values of its template.
async fn reset(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let role: RoleId = id(&role)?;
    let expected = Some(if_match(&headers)?);
    let access = shared.access()?;
    let actor = access
        .acting(&acting, ROLE_MANAGE, access.campus_of_role(role).await?)
        .await?;
    access.reset_to_template(actor, role, expected, true).await?;
    answer(access, &acting, role).await
}

/// Sets the value a role gives a permission.
async fn set_value(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path((role, permission)): Path<(String, String)>,
    headers: HeaderMap,
    Body(body): Body<RoleValue>,
) -> ApiResult<Response> {
    let change = RoleChange {
        values: BTreeMap::from([(permission, body.value)]),
        ..RoleChange::default()
    };
    change_and_answer(&shared, &acting, id(&role)?, &headers, &change).await
}

/// Sets whether a role asks for a second factor.
async fn second_factor(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(role): Path<String>,
    headers: HeaderMap,
    Body(body): Body<SecondFactor>,
) -> ApiResult<Response> {
    let change = RoleChange {
        second_factor_required: Some(body.required),
        ..RoleChange::default()
    };
    change_and_answer(&shared, &acting, id(&role)?, &headers, &change).await
}

/// What the caller may do in a scope.
async fn abilities(
    State(shared): State<Shared>,
    Extension(acting): Extension<Acting>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let found = shared.access()?.abilities(&acting.actor, id(&scope)?).await?;
    Ok(Json(found).into_response())
}
