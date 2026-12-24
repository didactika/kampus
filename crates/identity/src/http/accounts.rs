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

//! The accounts of a campus, for those who manage them: invitations, service accounts, reading an account,
//! the changes of its status with `If-Match`, its second factors, and the API tokens of other accounts.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use kampus_access::{Actor, ScopeId};
use kampus_common::{Error, FieldError, PageRequest};
use kampus_db::references::ExternalReference;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, Identified, id, if_match, with_etag};
use serde::{Deserialize, Serialize};

use super::me::{TokenBody, created_token};
use super::{Caller, Shared};
use crate::permissions::{ACCOUNT_DELETE, ACCOUNT_INVITE, ACCOUNT_READ, ACCOUNT_SUSPEND, TOKEN_MANAGE_ANY};
use crate::{AccountFilter, AccountId, AccountKind, AccountStatus, Identity, TokenId};

/// The operations of accounts managed by others.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/campuses/{campus}/accounts",
        "The accounts of a campus, newest first, a page at a time (query `q`, `status`, `kind`, `ids`, `limit`, `after`); deleted ones only with `status=deleted`",
    )
    .returns::<kampus_common::Page<crate::Account>>(),
    Operation::post(
        "/campuses/{campus}/accounts/transitions",
        "Suspend, reactivate or delete several accounts of a campus, each on its own",
    )
    .body::<BulkBody>()
    .returns::<Vec<Outcome>>(),
    Operation::post(
        "/campuses/{campus}/accounts",
        "Invite a person to a campus, or create them active with a password chosen for them",
    )
        .body::<InviteBody>()
        .creates::<Identified<AccountId>>(),
    Operation::post(
        "/campuses/{campus}/service-accounts",
        "Create a service account for an integration",
    )
    .body::<ServiceBody>()
    .creates::<Identified<AccountId>>(),
    Operation::get("/accounts/{id}", "An account, with its version as ETag").returns::<crate::Account>(),
    Operation::post(
        "/accounts/{id}/invitation",
        "Send the invitation of an account again, with a new link",
    )
    .accepted(),
    Operation::post(
        "/accounts/{id}/transitions",
        "Suspend, reactivate or delete an account",
    )
    .body::<TransitionBody>()
    .no_content(),
    Operation::post(
        "/accounts/{id}/tokens",
        "Create an API token for an account; shown this once",
    )
    .body::<TokenBody>()
    .creates::<crate::service::api_token::NewToken>(),
    Operation::get("/accounts/{id}/tokens", "The API tokens of an account, newest first")
        .returns::<Vec<crate::service::api_token::TokenSummary>>(),
    Operation::get("/accounts/{id}/sessions", "The open sessions of an account, newest first")
        .returns::<Vec<crate::SessionSummary>>(),
    Operation::delete("/accounts/{id}/sessions", "Sign an account out everywhere").returns::<Ended>(),
    Operation::delete("/accounts/{id}/sessions/{session}", "End one session of an account").no_content(),
    Operation::get(
        "/accounts/{id}/second-factors",
        "The second factors of an account, oldest first",
    )
    .returns::<Vec<crate::SecondFactor>>(),
    Operation::delete(
        "/accounts/{id}/second-factors",
        "Take every second factor and recovery code of another person away; their sessions end",
    )
    .no_content(),
    Operation::get(
        "/accounts/{id}/references",
        "The identifiers systems give an account",
    )
    .returns::<Vec<ExternalReference>>(),
    Operation::put(
        "/accounts/{id}/references/{system}",
        "Give an account the identifier a system uses for it",
    )
    .body::<ExternalId>()
    .returns::<Vec<ExternalReference>>(),
    Operation::delete(
        "/accounts/{id}/references/{system}",
        "Remove the identifier a system gave an account",
    )
    .no_content(),
    Operation::get(
        "/campuses/{campus}/accounts/by-reference/{system}/{external_id}",
        "The account a system knows by an identifier in a campus",
    )
    .returns::<crate::Account>(),
    Operation::delete("/tokens/{id}", "Revoke an API token of any account").no_content(),
];

/// The routes.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/campuses/{campus}/accounts", get(list).post(invite))
        .route("/campuses/{campus}/accounts/transitions", post(bulk))
        .route(
            "/campuses/{campus}/service-accounts",
            post(create_service_account),
        )
        .route("/accounts/{id}", get(account))
        .route("/accounts/{id}/transitions", post(transition))
        .route("/accounts/{id}/invitation", post(invite_again))
        .route("/accounts/{id}/tokens", get(tokens).post(create_token))
        .route("/accounts/{id}/sessions", get(sessions).delete(end_sessions))
        .route("/accounts/{id}/sessions/{session}", delete(end_session))
        .route(
            "/accounts/{id}/second-factors",
            get(second_factors).delete(reset_second_factors),
        )
        .route("/accounts/{id}/references", get(references))
        .route(
            "/accounts/{id}/references/{system}",
            axum::routing::put(set_reference).delete(remove_reference),
        )
        .route(
            "/campuses/{campus}/accounts/by-reference/{system}/{external_id}",
            get(by_reference),
        )
        .route("/tokens/{id}", delete(revoke_token))
}

/// An invitation.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct InviteBody {
    /// The email.
    email: String,
    /// The username; the email when absent.
    username: Option<String>,
    /// A password the manager chooses: the account is created active, and no invitation is sent.
    #[serde(default)]
    password: Option<String>,
}

/// A service account.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ServiceBody {
    /// Its username.
    username: String,
}

/// A change of status.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct TransitionBody {
    /// `suspended`, `active`, `deletion_scheduled` or `deletion_cancelled`.
    to: String,
    /// Why; kept with the change.
    #[serde(default)]
    reason: String,
}

/// The permission a change of status needs.
fn permission_of(to: &str) -> Result<&'static str, Error> {
    match to {
        "suspended" | "active" => Ok(ACCOUNT_SUSPEND),
        "deletion_scheduled" | "deletion_cancelled" => Ok(ACCOUNT_DELETE),
        _ => Err(Error::validation(
            "identity.transition_invalid",
            vec![FieldError::new("to", "one_of")],
        )),
    }
}

/// Applies a change of status to an account, on the version read when one is given.
async fn apply(
    identity: &Identity,
    actor: &Actor,
    account: AccountId,
    body: &TransitionBody,
    expected: Option<i32>,
) -> Result<(), Error> {
    match body.to.as_str() {
        "suspended" => identity.suspend(actor, account, &body.reason, expected).await,
        "active" => identity.reactivate(actor, account, &body.reason, expected).await,
        "deletion_scheduled" => {
            identity
                .schedule_deletion(actor, account, &body.reason, expected)
                .await
        }
        _ => identity.cancel_deletion(actor, account, expected).await,
    }
}

/// The most accounts one change of status in bulk takes.
const MAX_BULK: usize = 200;

/// What a list of accounts keeps, and its page.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ListQuery {
    /// Words found in the username or the email.
    #[serde(default)]
    q: Option<String>,
    /// Only the accounts in this status; without it, every account but the deleted ones.
    #[serde(default)]
    status: Option<AccountStatus>,
    /// Only the accounts of this kind.
    #[serde(default)]
    kind: Option<AccountKind>,
    /// How many accounts the page holds.
    #[serde(default)]
    limit: Option<u32>,
    /// The cursor of the page before.
    #[serde(default)]
    after: Option<String>,
    /// Only these accounts, by id, separated by commas; at most 200.
    #[serde(default)]
    ids: Option<String>,
}

/// The most accounts a list asks for by id.
const MOST_IDS: usize = 200;

/// The accounts a list asks for by id, separated by commas.
///
/// # Errors
///
/// `validation` for what is not an id, and `identity.too_many_ids` for more than 200.
pub fn ids_of(text: Option<&str>) -> ApiResult<Option<Vec<AccountId>>> {
    let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
        return Ok(None);
    };
    let ids = text
        .split(',')
        .map(|part| id(part.trim()))
        .collect::<ApiResult<Vec<AccountId>>>()?;
    if ids.len() > MOST_IDS {
        return Err(Error::validation(
            "identity.too_many_ids",
            vec![FieldError::new("ids", "at_most_200")],
        )
        .into());
    }
    Ok(Some(ids))
}

/// A change of status for several accounts of a campus.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct BulkBody {
    /// The accounts, at most two hundred.
    accounts: Vec<AccountId>,
    /// The change.
    #[serde(flatten)]
    change: TransitionBody,
}

/// What a change in bulk did to one account.
#[derive(Debug, Serialize, schemars::JsonSchema)]
struct Outcome {
    /// The account.
    account: AccountId,
    /// The code of the problem that stopped the change for it; absent when it was made.
    problem: Option<String>,
}

/// A created account.
fn created(account: AccountId) -> Response {
    (StatusCode::CREATED, Json(Identified { id: account })).into_response()
}

/// Invites a person.
async fn invite(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(body): Body<InviteBody>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let campus: ScopeId = id(&campus)?;
    let actor = caller.acting(identity, ACCOUNT_INVITE, campus).await?;
    let account = match body.password.as_deref() {
        Some(password) => {
            identity
                .create_person(actor, campus, &body.email, body.username.as_deref(), password)
                .await?
        }
        None => {
            identity
                .invite(actor, campus, &body.email, body.username.as_deref())
                .await?
        }
    };
    Ok(created(account))
}

/// Creates a service account.
async fn create_service_account(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(body): Body<ServiceBody>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let campus: ScopeId = id(&campus)?;
    let actor = caller.acting(identity, ACCOUNT_INVITE, campus).await?;
    let account = identity
        .create_service_account(actor, campus, &body.username)
        .await?;
    Ok(created(account))
}

/// Reads an account, with its version as `ETag`.
async fn account(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, ACCOUNT_READ, campus).await?;
    let read = identity.account(actor, account).await?;
    let version = read.version;
    Ok(with_etag(Json(read), version))
}

/// The accounts of a campus, a page at a time.
async fn list(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Query(query): Query<ListQuery>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let campus: ScopeId = id(&campus)?;
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let actor = caller.acting(identity, ACCOUNT_READ, campus).await?;
    let filter = AccountFilter {
        ids: ids_of(query.ids.as_deref())?,
        words: query.q,
        named: Vec::new(),
        status: query.status,
        kind: query.kind,
    };
    Ok(Json(identity.accounts(actor, campus, &filter, &page).await?).into_response())
}

/// Changes the status of several accounts of a campus, each on its own: one that cannot change says why,
/// and the others change.
async fn bulk(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(campus): Path<String>,
    Body(body): Body<BulkBody>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let campus: ScopeId = id(&campus)?;
    if body.accounts.is_empty() || body.accounts.len() > MAX_BULK {
        return Err(Error::validation(
            "identity.bulk_invalid",
            vec![FieldError::new("accounts", "length")],
        )
        .with_param("max", MAX_BULK.to_string())
        .into());
    }
    let actor = caller
        .acting(identity, permission_of(&body.change.to)?, campus)
        .await?;
    let mut outcomes = Vec::with_capacity(body.accounts.len());
    for &account in &body.accounts {
        let done = match identity.campus_of(account).await {
            Ok(of) if of == campus => apply(identity, actor, account, &body.change, None).await,
            Ok(_) | Err(_) => Err(Error::not_found("identity.account_not_found")),
        };
        outcomes.push(Outcome {
            account,
            problem: done.err().map(|e| e.code().to_owned()),
        });
    }
    Ok(Json(outcomes).into_response())
}

/// Changes the status of an account; `If-Match` refuses a change made on an old version.
async fn transition(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
    headers: HeaderMap,
    Body(body): Body<TransitionBody>,
) -> ApiResult<StatusCode> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let expected = Some(if_match(&headers)?);
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, permission_of(&body.to)?, campus).await?;
    apply(identity, actor, account, &body, expected).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Creates an API token for another account, such as a service account.
async fn create_token(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
    Body(body): Body<TokenBody>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, TOKEN_MANAGE_ANY, campus).await?;
    let token = identity.create_token_for(actor, account, body.request()?).await?;
    Ok(created_token(&token))
}

/// The API tokens of an account.
async fn tokens(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, TOKEN_MANAGE_ANY, campus).await?;
    Ok(Json(identity.tokens_of(actor, account).await?).into_response())
}

/// How many sessions ended.
#[derive(Debug, Serialize, schemars::JsonSchema)]
struct Ended {
    /// The sessions ended.
    ended: u64,
}

/// The open sessions of an account.
async fn sessions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller
        .acting(identity, crate::permissions::ACCOUNT_READ, campus)
        .await?;
    Ok(Json(identity.sessions_of(actor, account).await?).into_response())
}

/// Signs an account out everywhere.
async fn end_sessions(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller
        .acting(identity, crate::permissions::ACCOUNT_SUSPEND, campus)
        .await?;
    let ended = identity.end_sessions_of(actor, account, None).await?;
    Ok(Json(Ended { ended }).into_response())
}

/// The second factors of an account.
async fn second_factors(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, ACCOUNT_READ, campus).await?;
    let factors = identity.second_factors_of(actor, account).await?;
    Ok(Json(factors).into_response())
}

/// Takes the second factors of another person away; API tokens do not manage credentials.
async fn reset_second_factors(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .identity()?
        .reset_second_factors(caller.session()?, id(&account)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ends one session of an account.
async fn end_session(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((account, session)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller
        .acting(identity, crate::permissions::ACCOUNT_SUSPEND, campus)
        .await?;
    identity
        .end_sessions_of(actor, account, Some(id(&session)?))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Revokes the API token of any account.
async fn revoke_token(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(token): Path<String>,
) -> ApiResult<StatusCode> {
    let identity = shared.identity()?;
    let token: TokenId = id(&token)?;
    let actor = caller.acting(identity, TOKEN_MANAGE_ANY, caller.campus).await?;
    identity.revoke_token(actor, token).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The identifier a system gives an account.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ExternalId {
    /// The identifier.
    external_id: String,
}

/// The identifiers systems give an account.
async fn references(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<Response> {
    let references = shared
        .identity()?
        .account_references(&caller.actor, id(&account)?)
        .await?;
    Ok(Json(references).into_response())
}

/// Gives an account the identifier a system uses for it.
async fn set_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((account, system)): Path<(String, String)>,
    Body(body): Body<ExternalId>,
) -> ApiResult<Response> {
    let reference = kampus_db::references::ExternalReference::new(&system, &body.external_id)?;
    let identity = shared.identity()?;
    let stored = identity.account(&caller.actor, id(&account)?).await?;
    let actor = caller.acting(identity, ACCOUNT_INVITE, stored.campus).await?;
    let references = identity
        .set_account_reference(actor, stored.id, &reference)
        .await?;
    Ok(Json(references).into_response())
}

/// Removes the identifier a system gave an account.
async fn remove_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((account, system)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    let identity = shared.identity()?;
    let stored = identity.account(&caller.actor, id(&account)?).await?;
    let actor = caller.acting(identity, ACCOUNT_INVITE, stored.campus).await?;
    identity
        .remove_account_reference(actor, stored.id, &system)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The account a system knows by an identifier in a campus.
async fn by_reference(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((campus, system, external_id)): Path<(String, String, String)>,
) -> ApiResult<Response> {
    let campus: ScopeId = id(&campus)?;
    let reference = kampus_db::references::ExternalReference::new(&system, &external_id)?;
    let identity = shared.identity()?;
    let actor = caller.acting(identity, ACCOUNT_READ, campus).await?;
    let account = identity.account_by_reference(actor, campus, &reference).await?;
    Ok(Json(account).into_response())
}

/// Sends the invitation of an account again.
async fn invite_again(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<StatusCode> {
    let identity = shared.identity()?;
    let account: AccountId = id(&account)?;
    let campus = identity.campus_of(account).await?;
    let actor = caller.acting(identity, ACCOUNT_INVITE, campus).await?;
    identity.invite_again(actor, account).await?;
    Ok(StatusCode::ACCEPTED)
}
