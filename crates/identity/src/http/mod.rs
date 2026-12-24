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
// @package   kampus-identity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The HTTP routes of identity and the authentication of every request: the session cookie or an API token
//! becomes the caller of the request, which every module reads. A request that changes something with the
//! cookie must carry the `X-Kampus` header, which other sites cannot send.

mod accounts;
mod auth;
mod me;
mod oidc;

pub use accounts::ids_of;

use std::net::SocketAddr;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kampus_access::{Acting, Actor, BrowserSession, ScopeId};
use kampus_common::{Error, ErrorKind, Result, Timestamp};
use kampus_module::ServiceContext;
use kampus_module::http::ApiError;

use crate::service::api_token::TokenAuth;
use crate::service::second_factor::SECOND_FACTOR_DEMANDED;
use crate::service::session::Client;
use crate::{Identity, Session};

/// The operations of the routes, one list per file of routes.
pub const OPERATIONS: &[&[kampus_module::Operation]] = &[
    auth::OPERATIONS,
    me::OPERATIONS,
    accounts::OPERATIONS,
    oidc::OPERATIONS,
];

/// The cookie that carries the session.
pub const SESSION_COOKIE: &str = "kampus_session";

/// The cookie that keeps the state of a sign-in at an identity provider.
pub const FLOW_COOKIE: &str = "kampus_oidc";

/// The header a cookie-authenticated request that changes something carries.
pub const CSRF_HEADER: &str = "x-kampus";

/// How long the flow cookie of a provider sign-in lasts, in seconds.
const FLOW_MAX_AGE: i64 = 10 * 60;

/// The campus a request is for, set by the server before authentication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentCampus(pub ScopeId);

/// What the routes of identity need from the configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpSettings {
    /// The public address of the site; cookies are secure when it is HTTPS.
    pub site_url: String,
    /// The public address the routes are served under, for the links of providers.
    pub api_url: String,
    /// The public address of the web client, which serves the routes under the same path: where a browser that
    /// signs in through a provider comes back to. None without a client.
    pub client_url: Option<String>,
}

impl HttpSettings {
    /// Whether cookies are sent only over HTTPS.
    fn secure(&self) -> bool {
        self.site_url.starts_with("https://")
    }
}

/// Who makes a request.
#[derive(Debug, Clone)]
pub struct Caller {
    /// The actor: a visitor of the campus when nobody signed in, and a role while the session sees a scope as one.
    pub actor: Actor,
    /// The campus of the request.
    pub campus: ScopeId,
    /// The session, when the request carries one.
    pub session: Option<Session>,
    /// The API token, when the request carries one.
    pub token: Option<TokenAuth>,
    /// Where the request comes from.
    pub client: Client,
    /// Why the session the request carries does not count, when it is there and the person can do something about it.
    pub refused: Option<&'static str>,
}

impl Caller {
    /// The answer to whoever is not signed in and must be: why their session does not count, or that they have none.
    fn not_signed_in(&self) -> Error {
        Error::unauthenticated(self.refused.unwrap_or("identity.sign_in_required"))
    }

    /// The session of a signed-in person; API tokens do not manage credentials.
    ///
    /// # Errors
    ///
    /// `permission_denied` (`access.token_personal`) with an API token, `unauthenticated`
    /// (`identity.sign_in_required`) without a session.
    pub fn session(&self) -> Result<&Session> {
        if self.token.is_some() {
            kampus_access::person_only()?;
        }
        self.session.as_ref().ok_or_else(|| self.not_signed_in())
    }

    /// The actor, when the request is authenticated by a session or a token.
    ///
    /// # Errors
    ///
    /// `unauthenticated` (`identity.sign_in_required`) for a visitor.
    pub fn signed_in(&self) -> Result<&Actor> {
        if matches!(self.actor, Actor::Visitor(_)) {
            Err(self.not_signed_in())
        } else {
            Ok(&self.actor)
        }
    }

    /// The account of a signed-in caller.
    ///
    /// # Errors
    ///
    /// `unauthenticated` (`identity.sign_in_required`) for a visitor.
    pub fn account(&self) -> Result<crate::AccountId> {
        match self.actor {
            Actor::Principal(account) | Actor::ViewAs(account, _) => Ok(account),
            Actor::Visitor(_) => Err(self.not_signed_in()),
        }
    }

    /// What the request acts with, as the modules that cannot see a caller read it: the actor, what its API token
    /// carries and the session of its browser.
    #[must_use]
    pub fn as_acting(&self) -> Acting {
        Acting {
            actor: self.actor,
            carried: self.token.as_ref().map(TokenAuth::carried),
            session: self.session.as_ref().map(|session| BrowserSession {
                id: session.id.as_uuid(),
                proven_until: session.proven_until,
                expires_at: session.expires_at,
            }),
        }
    }

    /// The actor for an operation that needs a permission in a scope: an API token acts only within what
    /// it carries, while a session acts as its account and the service checks the permission.
    ///
    /// # Errors
    ///
    /// `permission_denied` (`access.token_scope`) when the token does not carry the permission there.
    pub async fn acting(&self, identity: &Identity, permission: &str, scope: ScopeId) -> Result<&Actor> {
        if self.token.is_some() {
            identity
                .access
                .acting(&self.as_acting(), permission, scope)
                .await?;
        }
        Ok(&self.actor)
    }
}

/// The value of a cookie.
pub(crate) fn cookie<'h>(headers: &'h HeaderMap, name: &str) -> Option<&'h str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

/// A `Set-Cookie` header: HTTP only, same site, secure over HTTPS; an empty value removes the cookie.
fn set_cookie(settings: &HttpSettings, name: &str, value: &str, max_age: i64) -> Result<HeaderValue> {
    let secure = if settings.secure() { "; Secure" } else { "" };
    let age = if value.is_empty() { 0 } else { max_age };
    HeaderValue::from_str(&format!(
        "{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={age}{secure}"
    ))
    .map_err(|_| Error::internal("identity.cookie_invalid"))
}

/// Authenticates a request: the session cookie or a `Bearer` API token becomes its [`Caller`]; without
/// either, the caller is a visitor of the campus. An invalid token is refused; an expired cookie is a
/// visitor, and so is the session of someone who must give a second factor and did not, whose changes are refused
/// saying so until they sign in again. Changes made with the cookie need the `X-Kampus` header. While the session sees a
/// scope as another role the request acts as that role. A request with a token is served under the limit of what the
/// token carries, whatever the route checks.
pub async fn authenticate(State(identity): State<Identity>, mut request: Request, next: Next) -> Response {
    let campus = request.extensions().get::<CurrentCampus>().map(|c| c.0);
    let client = client_of(&request);
    let changes = !matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    let signing_in = request.uri().path().contains("/identity/auth/");
    match caller(
        &identity,
        campus,
        client,
        request.headers().clone(),
        changes,
        signing_in,
    )
    .await
    {
        Ok(caller) => {
            let acting = caller.as_acting();
            request.extensions_mut().insert(acting.clone());
            request
                .extensions_mut()
                .insert(identity.access.authorized(acting.actor));
            request.extensions_mut().insert(caller);
            kampus_access::within_token(acting, next.run(request)).await
        }
        Err(error) => ApiError(error).into_response(),
    }
}

/// Where a request comes from.
fn client_of(request: &Request) -> Client {
    Client {
        name: request
            .headers()
            .get(header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.chars().take(500).collect()),
        address: request
            .extensions()
            .get::<kampus_module::http::ClientAddress>()
            .map(|c| c.0)
            .or_else(|| {
                request
                    .extensions()
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|c| c.0.ip())
            })
            .map(|address| address.to_string()),
    }
}

/// The caller of a request.
async fn caller(
    identity: &Identity,
    campus: Option<ScopeId>,
    client: Client,
    headers: HeaderMap,
    changes: bool,
    signing_in: bool,
) -> Result<Caller> {
    let campus = campus.ok_or_else(|| Error::not_found("identity.campus_unknown"))?;
    if let Some(bearer) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
    {
        let token = identity.authenticate_token(bearer.trim()).await?;
        return Ok(Caller {
            actor: Actor::Principal(token.account),
            campus,
            session: None,
            token: Some(token),
            client,
            refused: None,
        });
    }
    let mut refused = None;
    let session = match cookie(&headers, SESSION_COOKIE) {
        Some(value) => match identity.authenticate(value).await {
            Ok(session) => Some(session),
            Err(error) if error.code() == SECOND_FACTOR_DEMANDED => {
                if changes && !signing_in {
                    return Err(error);
                }
                refused = Some(SECOND_FACTOR_DEMANDED);
                None
            }
            Err(error) if error.kind() == ErrorKind::Unauthenticated => None,
            Err(error) => return Err(error),
        },
        None => None,
    };
    if let Some(session) = session {
        if changes && !headers.contains_key(CSRF_HEADER) {
            return Err(Error::permission_denied("identity.csrf_header_missing"));
        }
        let viewing = identity
            .access
            .viewing(session.account, session.id.as_uuid())
            .await?;
        return Ok(Caller {
            actor: viewing.map_or(Actor::Principal(session.account), |id| {
                Actor::ViewAs(session.account, id)
            }),
            campus,
            session: Some(session),
            token: None,
            client,
            refused: None,
        });
    }
    Ok(Caller {
        actor: Actor::Visitor(campus),
        campus,
        session: None,
        token: None,
        client,
        refused,
    })
}

/// The routes of identity.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Shared {
        identity: context.service::<Identity>().ok(),
        settings: context.service::<HttpSettings>().ok(),
    };
    Router::new()
        .merge(auth::routes())
        .merge(me::routes())
        .merge(accounts::routes())
        .merge(oidc::routes())
        .with_state(shared)
}

/// What the handlers of identity share.
#[derive(Debug, Clone)]
pub(crate) struct Shared {
    /// The service.
    identity: Option<Identity>,
    /// The settings of the routes.
    settings: Option<HttpSettings>,
}

impl Shared {
    /// The service.
    pub(crate) fn identity(&self) -> Result<&Identity> {
        self.identity
            .as_ref()
            .ok_or_else(|| Error::internal("identity.service_missing"))
    }

    /// The settings of the routes.
    pub(crate) fn settings(&self) -> Result<&HttpSettings> {
        self.settings
            .as_ref()
            .ok_or_else(|| Error::internal("identity.settings_missing"))
    }

    /// The session cookie of a new session.
    pub(crate) fn session_cookie(&self, token: &str, expires_at: Timestamp) -> Result<HeaderValue> {
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let age = (expires_at.as_offset_date_time().unix_timestamp() - now).max(0);
        set_cookie(self.settings()?, SESSION_COOKIE, token, age)
    }

    /// The removal of the session cookie.
    pub(crate) fn cleared_session(&self) -> Result<HeaderValue> {
        set_cookie(self.settings()?, SESSION_COOKIE, "", 0)
    }

    /// The flow cookie of a provider sign-in, or its removal with an empty flow.
    pub(crate) fn flow_cookie(&self, flow: &str) -> Result<HeaderValue> {
        set_cookie(self.settings()?, FLOW_COOKIE, flow, FLOW_MAX_AGE)
    }
}
