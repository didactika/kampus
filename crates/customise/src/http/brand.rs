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

//! The routes of the brand of a scope: its logo and its mark, read by anyone with links that last a few minutes,
//! and set or taken away by whoever manages its theme.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::Error;
use kampus_files::FileId;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::{Deserialize, Serialize};

use super::Shared;
use crate::permissions::THEME_MANAGE;
use crate::{BrandKind, service::principal};

/// The operations of the brand.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/scopes/{scope}/brand",
        "The name, the logo and the mark that apply in a scope, with links to read them",
    )
    .returns::<Brand>(),
    Operation::put(
        "/scopes/{scope}/brand/{kind}",
        "Set the logo or the mark of a scope from an uploaded file, or take it away with null",
    )
    .body::<BrandBody>()
    .no_content(),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/scopes/{scope}/brand", get(brand))
        .route("/scopes/{scope}/brand/{kind}", put(set))
}

/// The brand that applies in a scope.
#[derive(Debug, Serialize, schemars::JsonSchema)]
struct Brand {
    /// The name the campus goes by.
    name: String,
    /// Its logo and its mark.
    assets: Vec<BrandView>,
}

/// An asset of the brand that applies in a scope.
#[derive(Debug, Serialize, schemars::JsonSchema)]
struct BrandView {
    /// What it is.
    kind: BrandKind,
    /// Its file.
    file: FileId,
    /// The scope that set it.
    scope: ScopeId,
    /// A link that reads it for a few minutes.
    url: String,
}

/// The file of an asset of the brand.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct BrandBody {
    /// A file uploaded into `customise.brand`, or null to take the asset away.
    file: Option<FileId>,
}

/// The kind of an asset in a path.
fn kind_of(text: &str) -> Result<BrandKind, Error> {
    match text {
        "logo" => Ok(BrandKind::Logo),
        "mark" => Ok(BrandKind::Mark),
        _ => Err(Error::not_found("customise.brand_kind_unknown")),
    }
}

/// The logo and the mark that apply in a scope.
async fn brand(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(scope): Path<String>,
) -> ApiResult<Response> {
    let scope: ScopeId = id(&scope)?;
    let files = shared
        .files
        .as_ref()
        .ok_or_else(|| Error::internal("customise.files_missing"))?;
    let mut views = Vec::new();
    for asset in shared.customise()?.brand(scope).await? {
        let link = files
            .signed_url(principal(&caller.actor), asset.file, &shared.services)
            .await?;
        views.push(BrandView {
            kind: asset.kind,
            file: asset.file,
            scope: asset.scope,
            url: link.url,
        });
    }
    Ok(Json(Brand {
        name: shared.customise()?.name(scope).await?,
        assets: views,
    })
    .into_response())
}

/// Sets or takes away the logo or the mark of a scope.
async fn set(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((scope, kind)): Path<(String, String)>,
    Body(body): Body<BrandBody>,
) -> ApiResult<StatusCode> {
    let scope: ScopeId = id(&scope)?;
    let actor = shared.acting(&caller, THEME_MANAGE, scope).await?;
    shared
        .customise()?
        .set_brand_asset(actor, scope, kind_of(&kind)?, body.file)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
