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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Requests to the internet: only to the hosts the manifest asks for (`http:api.example.org`), only by HTTPS.

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::bindings::widget::kampus::plugin::http as wit;
use crate::problem::{Problem, ProblemKind, Result};

pub use wit::Response;

/// A request that reads an address.
#[must_use]
pub fn get(url: impl Into<String>) -> Request {
    Request::new("GET", url)
}

/// A request that sends something to an address; a plugin may not make it while it renders.
#[must_use]
pub fn post(url: impl Into<String>) -> Request {
    Request::new("POST", url)
}

/// A request.
#[derive(Debug, Clone)]
pub struct Request(wit::Request);

impl Request {
    /// One with a method: `GET`, `POST`, `PUT`, `PATCH` or `DELETE`.
    #[must_use]
    pub fn new(method: impl Into<String>, url: impl Into<String>) -> Self {
        Self(wit::Request {
            method: method.into(),
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
        })
    }

    /// The same with a header more.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.headers.push((name.into(), value.into()));
        self
    }

    /// The same with a body.
    #[must_use]
    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.0.body = body.into();
        self
    }

    /// The same with a document as its body.
    ///
    /// # Errors
    ///
    /// `invalid` for something that cannot be written.
    pub fn json(self, body: &impl Serialize) -> Result<Self> {
        Ok(self
            .header("content-type", "application/json")
            .body(serde_json::to_vec(body)?))
    }

    /// Sends it and waits for its answer, whatever its status.
    ///
    /// # Errors
    ///
    /// `denied` for a host that was not granted, and `unavailable` when it does not answer.
    pub fn send(&self) -> Result<Response> {
        wit::send(&self.0)
    }
}

impl Response {
    /// Whether it went well.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The document it holds.
    ///
    /// # Errors
    ///
    /// `unavailable` when it did not go well or holds something else.
    pub fn document<T: DeserializeOwned>(&self) -> Result<T> {
        self.is_ok()
            .then(|| serde_json::from_slice(&self.body).ok())
            .flatten()
            .ok_or_else(|| Problem::new(ProblemKind::Unavailable, "http.answer_unexpected"))
    }
}
