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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of the folder: the tree, its changes, and the whole folder in one file.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_common::{Error, Result};
use kampus_files::support::headers;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;

use crate::service::Added;
use crate::{Entry, Folder, Folders};

/// The operations of this plugin, in the order the contract lists them.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/folders/{id}",
        "A folder as the caller finds it, by its course module: its files and folders by path",
    )
    .returns::<Folder>(),
    Operation::get(
        "/folders/{id}/archive",
        "The whole folder in a ZIP file, when it is offered",
    )
    .returns_media("application/zip"),
    Operation::post(
        "/folders/{id}/entries",
        "Add a file sent to `activity_folder.files`, numbered when its name is taken, or a folder",
    )
    .body::<Added>()
    .creates::<Entry>(),
    Operation::put(
        "/folders/{id}/entries/{entry}",
        "Give a file or a folder another path, with everything inside",
    )
    .body::<Moved>()
    .no_content(),
    Operation::delete(
        "/folders/{id}/entries/{entry}",
        "Delete a file, or a folder with everything inside",
    )
    .no_content(),
]];

/// Where something goes.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Moved {
    /// Its new path, with its name at the end.
    pub path: String,
}

/// What the routes share.
struct Shared {
    /// The service of this plugin.
    folders: Option<Folders>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn folders(&self) -> Result<&Folders> {
        self.folders
            .as_ref()
            .ok_or_else(|| Error::internal("activity_folder.service_missing"))
    }
}

/// The routes of this plugin, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        folders: context.service::<Folders>().ok(),
        context: context.clone(),
    });
    Router::new()
        .route("/folders/{id}", get(read))
        .route("/folders/{id}/archive", get(archive))
        .route("/folders/{id}/entries", post(add))
        .route("/folders/{id}/entries/{entry}", put(move_entry).delete(delete))
        .with_state(shared)
}

/// The folder as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Folder>> {
    let folder = shared
        .folders()?
        .folder(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(folder))
}

/// The folder whole, sent as it is made.
async fn archive(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let download = shared
        .folders()?
        .archive(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_owned()),
            (header::CONTENT_DISPOSITION, headers::attachment(&download.name)),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
        ],
        axum::body::Body::from_stream(download.content),
    ))
}

/// Adds a file or a folder.
async fn add(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(added): Body<Added>,
) -> ApiResult<impl IntoResponse> {
    let entry = shared
        .folders()?
        .add(&caller.actor, id(&module)?, added, &shared.context)
        .await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

/// Moves an entry, or gives it another name.
async fn move_entry(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, entry)): Path<(String, String)>,
    Body(Moved { path }): Body<Moved>,
) -> ApiResult<StatusCode> {
    shared
        .folders()?
        .move_entry(&caller.actor, id(&module)?, id(&entry)?, &path, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes an entry.
async fn delete(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path((module, entry)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    shared
        .folders()?
        .delete(&caller.actor, id(&module)?, id(&entry)?, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
