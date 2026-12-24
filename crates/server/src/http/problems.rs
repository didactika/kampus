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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Every error of the API is problem details: what the framework refuses before a handler runs, such as a query that
//! does not parse, a method a route does not have or a body that is too large, and a handler that panics.

use std::any::Any;

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::{ALLOW, CONTENT_TYPE};
use axum::middleware::Next;
use axum::response::Response;
use kampus_common::{Error, ErrorKind};
use kampus_module::http::{problem, problem_as};

/// The content type of problem details.
const PROBLEM: &str = "application/problem+json";

/// The longest reason of the framework kept, in bytes.
const REASON: usize = 4 * 1024;

/// Answers problem details in place of an error answered as text, with its status.
pub async fn uniform(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    let status = response.status();
    let described = response
        .headers()
        .get(CONTENT_TYPE)
        .is_some_and(|kind| kind.as_bytes() == PROBLEM.as_bytes());
    if described || !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    let (parts, body) = response.into_parts();
    let reason = to_bytes(body, REASON).await.unwrap_or_default();
    let error = match status {
        StatusCode::METHOD_NOT_ALLOWED => Error::not_found("server.method_not_allowed"),
        StatusCode::PAYLOAD_TOO_LARGE => Error::new(ErrorKind::TooLarge, "server.body_too_large"),
        status if status.is_server_error() => Error::internal("server.failed")
            .with_param("status", status.as_u16().to_string())
            .with_param("reason", String::from_utf8_lossy(&reason)),
        _ => Error::validation("server.request_invalid", vec![])
            .with_param("reason", String::from_utf8_lossy(&reason)),
    };
    let mut answer = problem_as(&error, status);
    if let Some(allowed) = parts.headers.get(ALLOW) {
        answer.headers_mut().insert(ALLOW, allowed.clone());
    }
    answer
}

/// The answer to a request whose handler panicked: an internal error, instead of a connection closed without one.
#[must_use]
#[allow(
    clippy::needless_pass_by_value,
    reason = "the signature of the layer that calls it"
)]
pub fn panicked(panic: Box<dyn Any + Send>) -> Response<Body> {
    let message = panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    problem(&Error::internal("server.panicked").with_param("message", message))
}
