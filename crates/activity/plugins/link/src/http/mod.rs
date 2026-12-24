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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of this plugin, served under its name: `/api/v1/activity_link/…`.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_common::{Error, Result};
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, id};
use kampus_module::{Operation, ServiceContext};

use crate::{Link, Links};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/links/{id}",
        "A link as the caller finds it, by its course module: its address, its site and how it opens",
    )
    .returns::<Link>(),
    Operation::get(
        "/links/{id}/frame",
        "The page that shows a link inside that of its activity, for a site the campus allows",
    )
    .returns_media("text/html"),
]];

/// What the handlers share.
#[derive(Debug, Clone)]
struct Shared {
    /// The service of this plugin.
    links: Option<Links>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn links(&self) -> Result<&Links> {
        self.links
            .as_ref()
            .ok_or_else(|| Error::internal("activity_link.service_missing"))
    }
}

/// The routes of this plugin.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        links: context.service::<Links>().ok(),
        context: context.clone(),
    });
    Router::new()
        .route("/links/{id}", get(read))
        .route("/links/{id}/frame", get(frame))
        .with_state(shared)
}

/// A link as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Link>> {
    let link = shared
        .links()?
        .link(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(link))
}

/// A page with nothing but the site of a link, which the page of the activity shows inside. Its own policy lets it hold
/// that site and no other, so the policy of the client needs to name none.
async fn frame(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Response> {
    let address = shared
        .links()?
        .framed(&caller.actor, id(&module)?, &shared.context)
        .await?;
    let policy = format!(
        "default-src 'none'; style-src 'unsafe-inline'; frame-src {}; frame-ancestors 'self'; base-uri 'none'",
        address.origin().ascii_serialization()
    );
    let address = address.as_str().replace('&', "&amp;").replace('"', "&quot;");
    let page = format!(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"referrer\" content=\"strict-origin-when-cross-origin\"><title></title>\
         <style>html,body,iframe{{margin:0;border:0;width:100%;height:100%;display:block;overflow:hidden}}</style>\
         <iframe src=\"{address}\" allow=\"fullscreen; encrypted-media; picture-in-picture\" allowfullscreen \
         sandbox=\"allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox allow-presentation\"></iframe>"
    );
    Ok((
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8".to_owned()),
            (header::CONTENT_SECURITY_POLICY, policy),
            (header::CACHE_CONTROL, "private, no-store".to_owned()),
        ],
        page,
    )
        .into_response())
}
