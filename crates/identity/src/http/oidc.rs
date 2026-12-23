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

//! Signing in through an identity provider and configuring the providers of a campus. The state of a
//! sign-in waits in a cookie while the browser is at the provider.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::Error;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, Identified, id};
use serde::Deserialize;

use super::{Caller, FLOW_COOKIE, Shared, cookie};
use crate::permissions::PROVIDER_MANAGE;
use crate::service::oidc::{OidcOutcome, ProviderConfig};
use crate::service::sign_in::SignInOutcome;
use crate::{LinkingPolicy, ProviderId};

/// The operations of signing in through identity providers.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/campuses/{campus}/identity-providers",
        "The identity providers of a campus",
    )
    .returns::<Vec<crate::service::oidc::Provider>>(),
    Operation::post(
        "/campuses/{campus}/identity-providers",
        "Add an identity provider to a campus",
    )
    .body::<ProviderBody>()
    .creates::<Identified<ProviderId>>(),
    Operation::get(
        "/auth/oidc/{provider}/start",
        "Send the browser to the provider to sign in",
    )
    .redirects(303),
    Operation::get(
        "/auth/oidc/{provider}/callback",
        "Finish a sign-in with what the provider sent back",
    )
    .returns::<super::auth::SignInAnswer>(),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route(
            "/campuses/{campus}/identity-providers",
            get(providers).post(add_provider),
        )
        .route("/auth/oidc/{provider}/start", get(start))
        .route("/auth/oidc/{provider}/callback", get(callback))
}

/// A provider to configure.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ProviderBody {
    /// The name people know it by; the host of its issuer when left out.
    #[serde(default)]
    name: Option<String>,
    /// The issuer URL.
    issuer: String,
    /// The client id at the provider.
    client: String,
    /// The client secret.
    client_secret: String,
    /// `subject_only`, `verified_email` or `confirm`.
    linking_policy: String,
}

/// What a provider sends back.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct CallbackQuery {
    /// The authorization code; none when the person refused.
    code: Option<String>,
    /// The state of the sign-in.
    state: Option<String>,
}

/// The providers of a campus, for its sign-in page.
async fn providers(State(shared): State<Shared>, Path(campus): Path<String>) -> ApiResult<Response> {
    let campus: ScopeId = id(&campus)?;
    let providers = shared.identity()?.providers(campus).await?;
    Ok(Json(providers).into_response())
}

/// Configures a provider.
async fn add_provider(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(body): Body<ProviderBody>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let campus: ScopeId = id(&campus)?;
    let linking_policy: LinkingPolicy = body.linking_policy.parse()?;
    let actor = caller.acting(identity, PROVIDER_MANAGE, campus).await?;
    let provider = identity
        .add_provider(
            actor,
            campus,
            ProviderConfig {
                name: body.name,
                issuer: body.issuer,
                client: body.client,
                client_secret: body.client_secret,
                linking_policy,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(Identified { id: provider })).into_response())
}

/// What a sign-in at a provider is started for.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct StartQuery {
    /// To link an identity to the account that asks for it, instead of signing in.
    #[serde(default)]
    link: bool,
}

/// Sends the browser to the provider, keeping the state of the sign-in in a cookie. The provider sends it back to the
/// web client, when there is one, so the session is opened where the person uses it.
async fn start(
    State(shared): State<Shared>,
    Path(provider): Path<String>,
    Query(query): Query<StartQuery>,
) -> ApiResult<Response> {
    let provider: ProviderId = id(&provider)?;
    let settings = shared.settings()?;
    let api = settings.api_url.trim_end_matches('/');
    let base = settings.client_url.as_deref().map_or_else(
        || api.to_owned(),
        |client| {
            let path = api
                .strip_prefix(settings.site_url.trim_end_matches('/'))
                .unwrap_or_default();
            format!("{}{path}", client.trim_end_matches('/'))
        },
    );
    let redirect = format!("{base}/{}/auth/oidc/{provider}/callback", crate::module::NAME);
    let started = shared
        .identity()?
        .oidc_start(provider, &redirect, query.link)
        .await?;
    Ok((
        StatusCode::SEE_OTHER,
        [
            (header::SET_COOKIE, shared.flow_cookie(&started.flow)?),
            (
                header::LOCATION,
                started
                    .authorize_url
                    .parse()
                    .map_err(|_| Error::internal("identity.oidc_url_invalid"))?,
            ),
        ],
    )
        .into_response())
}

/// Finishes the sign-in with what the provider sent back. A browser goes on to the page of the web client that takes
/// it from there; an application reads the answer.
async fn callback(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> ApiResult<Response> {
    let client = shared
        .settings()?
        .client_url
        .as_deref()
        .filter(|_| asks_for_page(&headers))
        .map(|url| url.trim_end_matches('/').to_owned());
    let finished = finish(&shared, &caller, &headers, &query).await;
    let mut response = match (finished, client) {
        (Ok(outcome), Some(client)) => to_client(&shared, &client, outcome)?,
        (Ok(outcome), None) => match outcome {
            OidcOutcome::SignedIn(outcome) => super::auth::signed_in(&shared, outcome)?,
            OidcOutcome::ConfirmLink { link, .. } => {
                Json(super::auth::SignInAnswer::ConfirmLink { link }).into_response()
            }
        },
        (Err(error), Some(client)) => {
            tracing::info!(code = error.code(), "a sign-in through a provider did not finish");
            see(&format!("{client}/sign-in?problem={}", error.code()))?
        }
        (Err(error), None) => return Err(error.into()),
    };
    response
        .headers_mut()
        .append(header::SET_COOKIE, shared.flow_cookie("")?);
    Ok(response)
}

/// Whether a request comes from a browser that goes from page to page.
fn asks_for_page(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"))
}

/// Finishes the flow of the cookie with the code the provider sent back.
async fn finish(
    shared: &Shared,
    caller: &Caller,
    headers: &HeaderMap,
    query: &CallbackQuery,
) -> kampus_common::Result<OidcOutcome> {
    let (Some(code), Some(state)) = (&query.code, &query.state) else {
        return Err(Error::unauthenticated("identity.oidc_refused"));
    };
    let flow = cookie(headers, FLOW_COOKIE)
        .ok_or_else(|| Error::validation("identity.oidc_flow_invalid", vec![]))?;
    shared
        .identity()?
        .oidc_callback(flow, code, state, &caller.client)
        .await
}

/// A redirection to an address.
fn see(address: &str) -> kampus_common::Result<Response> {
    let location = address
        .parse::<axum::http::HeaderValue>()
        .map_err(|_| Error::internal("identity.oidc_url_invalid"))?;
    Ok((StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response())
}

/// Takes the browser to the page of the web client that goes on from an outcome. What is secret travels after the
/// `#`, which no server sees.
fn to_client(shared: &Shared, client: &str, outcome: OidcOutcome) -> kampus_common::Result<Response> {
    match outcome {
        OidcOutcome::SignedIn(SignInOutcome::SignedIn(session)) => {
            let mut response = see(&format!("{client}/"))?;
            response.headers_mut().append(
                header::SET_COOKIE,
                shared.session_cookie(&session.token, session.session.expires_at)?,
            );
            Ok(response)
        }
        OidcOutcome::SignedIn(SignInOutcome::SecondFactorRequired { challenge, methods }) => {
            let methods: Vec<&str> = methods.iter().map(|m| m.as_str()).collect();
            see(&format!(
                "{client}/sign-in#challenge={challenge}&methods={}",
                methods.join(",")
            ))
        }
        OidcOutcome::ConfirmLink { link, asked: true } => {
            see(&format!("{client}/account?tab=access#link={link}"))
        }
        OidcOutcome::ConfirmLink { link, asked: false } => see(&format!("{client}/sign-in#link={link}")),
    }
}
