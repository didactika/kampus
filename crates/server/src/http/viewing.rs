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
//! Seeing as another role never changes anything: while the session of a request sees a scope as a role, only what reads
//! is served, whichever module answers and whatever its permission. That is every `GET`, and the operations a module
//! declares as [`kampus_module::Operation::while_viewing`]; a route that declares nothing is refused.

use axum::extract::{MatchedPath, Request};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kampus_access::{Acting, Actor};
use kampus_common::Error;
use kampus_module::http::ApiError;

use super::API_PREFIX;
use super::openapi::declared;
use crate::wiring::registry::MODULES;

/// Refuses a request that would change something while its session sees a scope as another role, with
/// `permission_denied` (`access.view_as_read_only`).
pub async fn read_only(request: Request, next: Next) -> Response {
    let viewing = request
        .extensions()
        .get::<Acting>()
        .is_some_and(|acting| matches!(acting.actor, Actor::ViewAs(..)));
    if viewing && !reads(&request) {
        return ApiError(Error::permission_denied("access.view_as_read_only")).into_response();
    }
    next.run(request).await
}

/// Whether a request only reads, or is of those declared for whoever sees as another role.
fn reads(request: &Request) -> bool {
    if matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        return true;
    }
    let method = request.method().as_str().to_lowercase();
    request
        .extensions()
        .get::<MatchedPath>()
        .and_then(|path| path.as_str().strip_prefix(API_PREFIX))
        .and_then(|path| declared(MODULES, &method, path))
        .is_some_and(|operation| operation.while_viewing)
}
