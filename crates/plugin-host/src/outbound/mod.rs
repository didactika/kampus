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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The requests plugins send to the internet: HTTPS to a host the plugin declares and the campus granted, reached at an
//! address of the public internet, whose answer is bounded in time and in size. The address is looked up once, checked
//! and used, so a name that changes its answer in between leads nowhere else, and a redirect is answered to the plugin,
//! never followed.

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use kampus_common::net::is_public;
use kampus_common::{Error, FieldError, Result};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, Url};

/// The longest address, in characters.
const MAX_URL: usize = 4000;

/// The largest body sent, in bytes.
pub const MAX_BODY: usize = 1024 * 1024;

/// The largest body received, in bytes.
pub const MAX_ANSWER: usize = 1024 * 1024;

/// The most headers sent.
const MAX_HEADERS: usize = 50;

/// The largest headers sent, all together, in bytes.
const MAX_HEADER_BYTES: usize = 16 * 1024;

/// How long a request takes at most, with its answer.
const TIMEOUT: Duration = Duration::from_secs(10);

/// How long it waits for the other side to answer the call at all.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// The headers the connection writes by itself: a plugin that wrote them could say it is another host, or hide a second
/// request in the first.
const RESERVED: [&str; 12] = [
    "host",
    "connection",
    "content-length",
    "transfer-encoding",
    "te",
    "trailer",
    "upgrade",
    "keep-alive",
    "expect",
    "proxy-authorization",
    "proxy-connection",
    "forwarded",
];

/// A request that passed the check.
#[derive(Debug, Clone)]
pub struct Request {
    /// Its method.
    pub method: Method,
    /// Where it goes: HTTPS, to a host the plugin may reach.
    pub url: Url,
    /// Its headers.
    pub headers: HeaderMap,
    /// Its body.
    pub body: Vec<u8>,
}

/// What came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The status.
    pub status: u16,
    /// The headers that are text.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

/// The error of a request that is not right.
fn wrong(field: &str, rule: &str) -> Error {
    Error::validation("http.invalid", vec![FieldError::new(field, rule)])
}

impl Request {
    /// Checks a request against the hosts a plugin may reach.
    ///
    /// # Errors
    ///
    /// `validation` (`http.invalid`) for one that is not well written, and `permission_denied` (`http.host_refused`) for
    /// a host the plugin did not declare.
    pub fn check(
        hosts: &BTreeSet<String>,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: Vec<u8>,
    ) -> Result<Self> {
        let method = match method {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "PATCH" => Method::PATCH,
            "DELETE" => Method::DELETE,
            _ => return Err(wrong("method", "one_of")),
        };
        if url.len() > MAX_URL {
            return Err(wrong("url", "length"));
        }
        let url = Url::parse(url).map_err(|_| wrong("url", "format"))?;
        let plain = url.scheme() == "https"
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none();
        if !plain {
            return Err(wrong("url", "https"));
        }
        let host = url.domain().ok_or_else(|| wrong("url", "host"))?;
        if !hosts.contains(host) {
            return Err(Error::permission_denied("http.host_refused").with_param("host", host.to_owned()));
        }
        if body.len() > MAX_BODY {
            return Err(wrong("body", "length"));
        }
        Ok(Self {
            method,
            headers: checked_headers(headers)?,
            body,
            url,
        })
    }
}

/// The headers of a request, without the ones the connection writes.
fn checked_headers(headers: &[(String, String)]) -> Result<HeaderMap> {
    let bytes: usize = headers.iter().map(|(name, value)| name.len() + value.len()).sum();
    if headers.len() > MAX_HEADERS || bytes > MAX_HEADER_BYTES {
        return Err(wrong("headers", "length"));
    }
    let mut checked = HeaderMap::new();
    for (name, value) in headers {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| wrong("headers", "name"))?;
        if RESERVED.contains(&name.as_str()) || name.as_str().starts_with("x-forwarded-") {
            return Err(wrong("headers", "reserved"));
        }
        let value = HeaderValue::from_str(value).map_err(|_| wrong("headers", "text"))?;
        checked.append(name, value);
    }
    Ok(checked)
}

/// Finds the addresses of a host.
#[async_trait]
pub trait Resolver: Send + Sync {
    /// The addresses of a host, with the port of HTTPS.
    async fn addresses(&self, host: &str) -> std::io::Result<Vec<SocketAddr>>;
}

/// The names of the network the server is in.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemResolver;

#[async_trait]
impl Resolver for SystemResolver {
    async fn addresses(&self, host: &str) -> std::io::Result<Vec<SocketAddr>> {
        Ok(tokio::net::lookup_host((host, 443)).await?.collect())
    }
}

/// Sends the requests of plugins.
#[derive(Clone)]
pub struct Outbound {
    /// Finds the addresses of a host.
    resolver: Arc<dyn Resolver>,
}

impl std::fmt::Debug for Outbound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Outbound").finish_non_exhaustive()
    }
}

impl Default for Outbound {
    fn default() -> Self {
        Self::new(Arc::new(SystemResolver))
    }
}

impl Outbound {
    /// One that finds the addresses its own way.
    #[must_use]
    pub fn new(resolver: Arc<dyn Resolver>) -> Self {
        Self { resolver }
    }

    /// Sends a request and reads its answer.
    ///
    /// # Errors
    ///
    /// `permission_denied` (`http.address_refused`) when any address of the host is not of the public internet,
    /// `validation` (`http.answer_too_large`) for an answer past its size, and `unavailable` (`http.unreachable`) when
    /// it cannot be reached in time.
    pub async fn send(&self, request: Request) -> Result<Answer> {
        tokio::time::timeout(TIMEOUT, self.exchange(request))
            .await
            .unwrap_or_else(|_| Err(Error::unavailable("http.unreachable").with_param("reason", "timeout")))
    }

    /// Sends a request, however long it takes.
    async fn exchange(&self, request: Request) -> Result<Answer> {
        let unreachable = |reason: &str| Error::unavailable("http.unreachable").with_param("reason", reason);
        let host = request
            .url
            .domain()
            .ok_or_else(|| wrong("url", "host"))?
            .to_owned();
        let addresses = self
            .resolver
            .addresses(&host)
            .await
            .map_err(|_| unreachable("name"))?;
        if addresses.is_empty() {
            return Err(unreachable("name"));
        }
        if !addresses.iter().all(|a| is_public(a.ip())) {
            return Err(Error::permission_denied("http.address_refused").with_param("host", host));
        }
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(TIMEOUT)
            .resolve_to_addrs(&host, &addresses)
            .build()
            .map_err(|error| Error::internal("http.client").with_source(error))?;
        let mut response = client
            .request(request.method, request.url)
            .headers(request.headers)
            .body(request.body)
            .send()
            .await
            .map_err(|_| unreachable("connection"))?;
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
            .collect();
        let status = response.status().as_u16();
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| unreachable("connection"))? {
            if body.len() + chunk.len() > MAX_ANSWER {
                return Err(Error::validation(
                    "http.answer_too_large",
                    vec![FieldError::new("body", "length")],
                ));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Answer {
            status,
            headers,
            body,
        })
    }
}
