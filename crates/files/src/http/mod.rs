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
// @package   kampus-files
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of files: opening an upload, sending its content and completing it; reading a file and
//! a link to it; and serving the content behind a link, with headers that never let it run in the
//! platform's origin.

mod quota;

use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use futures_util::StreamExt;
use kampus_access::ScopeId;
use kampus_common::{Error, Result};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::ServiceContext;
use kampus_module::http::{ApiResult, Body, id, problem_as};
use serde::Deserialize;

use crate::service::receive::{Sent, content_range};
use crate::service::serve::Part;
use crate::support::headers;
use crate::support::range::{Requested, requested};
use crate::{FileId, Files, UploadId};

/// The routes of files.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        files: context.service::<Files>().ok(),
        services: context.clone(),
    };
    Router::new()
        .route("/uploads", post(open))
        .route("/uploads/{id}", get(progress).put(send).post(complete))
        .route("/links", post(links))
        .route("/files/{id}", get(read))
        .route("/files/{id}/url", post(url))
        .route("/files/{id}/conversions/{kind}", get(conversion))
        .route("/content/{id}", get(content))
        .merge(quota::routes())
        .with_state(shared)
}

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[FILES, quota::OPERATIONS];

/// The operations of uploads, files and their content.
const FILES: &[Operation] = &[
    Operation::post("/uploads", "Open an upload into an area of a scope")
        .body::<OpenBody>()
        .creates::<crate::Upload>(),
    Operation::get(
        "/uploads/{id}",
        "An upload of the caller, with how much of its content arrived",
    )
    .returns::<crate::Upload>(),
    Operation::put(
        "/uploads/{id}",
        "Send the content of an open upload, or with Content-Range the part that goes on where the upload is",
    )
    .body_media("application/octet-stream")
    .returns::<crate::Upload>(),
    Operation::post("/uploads/{id}", "Complete an upload into a file").creates::<crate::File>(),
    Operation::get("/files/{id}", "A file the caller may read").returns::<crate::File>(),
    Operation::post(
        "/files/{id}/url",
        "A signed link that reads the file for a few minutes; with `download=true`, one that always saves it",
    )
    .returns::<crate::SignedUrl>()
    .while_viewing(),
    Operation::post(
        "/links",
        "Signed links to several files at once, such as those of a text; those the caller may not read are left out",
    )
    .body::<LinksBody>()
    .returns::<Vec<crate::LinkedFile>>()
    .while_viewing(),
    Operation::get(
        "/files/{id}/conversions/{kind}",
        "A conversion of a file, such as its thumbnail; 202 while it is queued",
    )
    .returns::<crate::service::convert::Conversion>(),
    Operation::get(
        "/content/{id}",
        "The content behind a signed link; with Range, 206 and the part asked for",
    )
    .returns_media("application/octet-stream"),
];

/// What the handlers share.
#[derive(Clone)]
struct Shared {
    /// The service.
    files: Option<Files>,
    /// The services of the process, for the modules that answer whether a file is readable.
    services: ServiceContext,
}

impl Shared {
    /// The service.
    fn files(&self) -> Result<&Files> {
        self.files
            .as_ref()
            .ok_or_else(|| Error::internal("files.service_missing"))
    }
}

/// An upload to open.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct OpenBody {
    /// The area.
    area: String,
    /// The scope it is for.
    scope: ScopeId,
    /// The name of the file.
    name: String,
    /// Its size in bytes.
    size: i64,
    /// The type the sender says it has; the content decides.
    #[serde(default)]
    media_type: Option<String>,
}

/// The files to link.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct LinksBody {
    /// The files, at most a hundred.
    files: Vec<FileId>,
}

/// What a link is asked for.
#[derive(Debug, Deserialize)]
struct Asked {
    /// Whether it saves the file, also when the browser could show it.
    #[serde(default)]
    download: bool,
}

/// The signature of a link.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Link {
    /// When it stops working, as a Unix time.
    expires: i64,
    /// Its signature.
    signature: String,
    /// The conversion it reads, such as `thumbnail`; the original when absent.
    #[serde(default)]
    kind: Option<String>,
    /// Whether it saves the file, also when the browser could show it.
    #[serde(default)]
    download: bool,
}

/// Opens an upload.
async fn open(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Body(body): Body<OpenBody>,
) -> ApiResult<Response> {
    let upload = shared
        .files()?
        .open_upload(
            &caller.actor,
            (&body.area, body.scope),
            &body.name,
            body.size,
            body.media_type.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(upload)).into_response())
}

/// An upload of the caller, with how much of its content arrived.
async fn progress(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(upload): Path<String>,
) -> ApiResult<Response> {
    let upload: UploadId = id(&upload)?;
    let upload = shared.files()?.upload(&caller.actor, upload).await?;
    Ok(Json(upload).into_response())
}

/// Receives the content of an upload, as the raw body, from its start or from where `Content-Range` says: read only
/// for the person who opened it, and no further than the size it was opened with.
async fn send(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(upload): Path<String>,
    request: Request,
) -> ApiResult<Response> {
    let upload: UploadId = id(&upload)?;
    let sent = match text(request.headers(), &header::CONTENT_RANGE) {
        Some(range) => content_range(range)?,
        None => Sent::Whole(text(request.headers(), &header::CONTENT_LENGTH).and_then(|l| l.parse().ok())),
    };
    let content = request.into_body().into_data_stream().map(|bytes| {
        bytes.map_err(|error| Error::unavailable("files.upload_interrupted").with_source(error))
    });
    let upload = shared
        .files()?
        .receive_upload(&caller.actor, upload, sent, content)
        .await?;
    Ok(Json(upload).into_response())
}

/// A header of a request, when it is there and is text.
fn text<'h>(headers: &'h HeaderMap, name: &header::HeaderName) -> Option<&'h str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Completes an upload into a file.
async fn complete(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(upload): Path<String>,
) -> ApiResult<Response> {
    let upload: UploadId = id(&upload)?;
    let file = shared.files()?.complete_upload(&caller.actor, upload).await?;
    Ok((StatusCode::CREATED, Json(file)).into_response())
}

/// A file the caller may read.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(file): Path<String>,
) -> ApiResult<Response> {
    let file: FileId = id(&file)?;
    let found = shared
        .files()?
        .file(&caller.actor, file, &shared.services)
        .await?;
    Ok(Json(found).into_response())
}

/// A link that reads a file for a few minutes.
async fn url(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(file): Path<String>,
    Query(asked): Query<Asked>,
) -> ApiResult<Response> {
    let file: FileId = id(&file)?;
    let files = shared.files()?;
    let link = if asked.download {
        files.download_url(&caller.actor, file, &shared.services).await?
    } else {
        files.signed_url(&caller.actor, file, &shared.services).await?
    };
    Ok(Json(link).into_response())
}

/// Links that read several files for a few minutes.
async fn links(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Body(body): Body<LinksBody>,
) -> ApiResult<Response> {
    let links = shared
        .files()?
        .signed_urls(&caller.actor, &body.files, &shared.services)
        .await?;
    Ok(Json(links).into_response())
}

/// The content of a file behind a valid link, whole or the part `Range` asks for, sent as the reader takes it: never
/// sniffed by the browser, sandboxed, and an attachment when it could run. What a link reads never changes, so its tag
/// is the file and the conversion, and a reader that had another (`If-Range`) gets the whole content.
async fn content(
    State(shared): State<Shared>,
    Path(file): Path<String>,
    Query(link): Query<Link>,
    asked: HeaderMap,
) -> ApiResult<Response> {
    let file: FileId = id(&file)?;
    let part = link.kind.as_deref().map_or(Part::Original, Part::Conversion);
    let files = shared.files()?;
    let found = files.content(file, part, link.expires, &link.signature).await?;
    let tag = format!("\"{file}{}\"", link.kind.map_or_default(|k| format!("-{k}")));
    let same = text(&asked, &header::IF_RANGE).is_none_or(|had| had == tag);
    let size = found.size;
    let (status, range) = match text(&asked, &header::RANGE)
        .filter(|_| same)
        .map_or(Requested::Whole, |range| requested(range, size))
    {
        Requested::Whole => (StatusCode::OK, 0..size),
        Requested::Part(range) => (StatusCode::PARTIAL_CONTENT, range),
        Requested::Nothing => {
            let of = [
                (header::CONTENT_RANGE, format!("bytes */{size}")),
                (header::ACCEPT_RANGES, "bytes".to_owned()),
            ];
            let error = Error::validation("files.range_invalid", vec![]).with_param("size", size.to_string());
            let told = problem_as(&error, StatusCode::RANGE_NOT_SATISFIABLE);
            return Ok((of, told).into_response());
        }
    };
    let length = range.end - range.start;
    let within = (status == StatusCode::PARTIAL_CONTENT).then(|| {
        [(
            header::CONTENT_RANGE,
            format!("bytes {}-{}/{size}", range.start, range.end - 1),
        )]
    });
    let data = files.read(&found, range).await?;
    let disposition = if link.download {
        headers::attachment(&found.file.name)
    } else {
        headers::disposition(&found.file.name, &found.media_type)
    };
    Ok((
        status,
        [
            (header::CONTENT_TYPE, found.media_type),
            (header::CONTENT_LENGTH, length.to_string()),
            (header::ACCEPT_RANGES, "bytes".to_owned()),
            (header::ETAG, tag),
            (header::CONTENT_DISPOSITION, disposition),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; sandbox".to_owned(),
            ),
            (header::CACHE_CONTROL, headers::CACHE_CONTROL.to_owned()),
        ],
        within,
        axum::body::Body::from_stream(data),
    )
        .into_response())
}

/// A conversion of a file the caller may read: `202` while it is made, and a link to it once done.
async fn conversion(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((file, kind)): Path<(String, String)>,
) -> ApiResult<Response> {
    let file: FileId = id(&file)?;
    let found = shared
        .files()?
        .conversion(&caller.actor, file, &kind, &shared.services)
        .await?;
    let status = if found.state == "queued" {
        StatusCode::ACCEPTED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(found)).into_response())
}
