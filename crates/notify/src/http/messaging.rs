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
// @package   kampus-notify
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of messaging: the conversations of the caller, their messages and the people they blocked.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use kampus_access::PrincipalId;
use kampus_common::PageRequest;
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body, id};
use serde::Deserialize;

use super::Shared;
use crate::service::conversation::Opening;
use crate::{ConversationId, MessageId};

/// The operations of messaging.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/conversations",
        "A page of the conversations of the caller (query `limit`, `after`)",
    )
    .returns::<kampus_common::Page<crate::Conversation>>(),
    Operation::post("/conversations", "Open a conversation with a person or a group")
        .body::<Opening>()
        .creates::<crate::Conversation>(),
    Operation::get("/conversations/{id}", "A conversation of the caller").returns::<crate::Conversation>(),
    Operation::get(
        "/conversations/{id}/messages",
        "A page of the messages of a conversation, newest first",
    )
    .returns::<kampus_common::Page<crate::Message>>(),
    Operation::post("/conversations/{id}/messages", "Send a message to a conversation")
        .body::<Writing>()
        .creates::<crate::Message>(),
    Operation::post(
        "/conversations/{id}/read",
        "Mark a conversation read up to its last message",
    )
    .no_content(),
    Operation::put("/conversations/{id}/mute", "Mute or unmute a conversation")
        .body::<Muting>()
        .no_content(),
    Operation::delete("/conversations/{id}/membership", "Leave a conversation").no_content(),
    Operation::delete("/messages/{id}", "Delete a message the caller sent").no_content(),
    Operation::get("/blocks", "The people the caller blocked").returns::<Vec<PrincipalId>>(),
    Operation::put("/blocks/{account}", "Block a person from messaging the caller").no_content(),
    Operation::delete("/blocks/{account}", "Unblock a person").no_content(),
    Operation::get(
        "/people",
        "The names of the people among some accounts the caller shares a conversation with (query `accounts`)",
    )
    .returns::<Vec<crate::Person>>(),
    Operation::get(
        "/recipients",
        "The people the caller may write to whose name holds some words (query `q`, `limit`)",
    )
    .returns::<Vec<crate::Person>>(),
];

/// The routes of messaging, under those of notify: people write to each other as themselves, so none of them is for
/// API tokens.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/conversations", get(conversations).post(open))
        .route("/conversations/{id}", get(conversation))
        .route("/conversations/{id}/messages", get(messages).post(send))
        .route("/conversations/{id}/read", post(read))
        .route("/conversations/{id}/mute", put(mute))
        .route("/conversations/{id}/membership", axum::routing::delete(leave))
        .route("/messages/{id}", axum::routing::delete(delete_message))
        .route("/blocks", get(blocked))
        .route("/blocks/{account}", put(block).delete(unblock))
        .route("/people", get(people))
        .route("/recipients", get(recipients))
        .route_layer(from_fn(kampus_access::http::person_only))
}

/// A page of a list.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Listing {
    /// How many items.
    limit: Option<u32>,
    /// Where the page starts.
    after: Option<String>,
}

impl Listing {
    /// The page asked for.
    fn page(&self) -> kampus_common::Result<PageRequest> {
        PageRequest::new(self.limit, self.after.as_deref())
    }
}

/// A message to send.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Writing {
    /// What it says, in rich text.
    #[serde(default)]
    body: String,
    /// The files uploaded to the area of messages to attach, in order.
    #[serde(default)]
    files: Vec<uuid::Uuid>,
}

/// Whether a conversation is muted.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Muting {
    /// Muted or not.
    muted: bool,
}

/// The conversations of the caller.
async fn conversations(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(listing): Query<Listing>,
) -> ApiResult<Response> {
    let page = shared
        .notify()?
        .conversations(&caller.actor, &listing.page()?)
        .await?;
    Ok(Json(page).into_response())
}

/// Opens a conversation.
async fn open(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Body(opening): Body<Opening>,
) -> ApiResult<Response> {
    let opened = shared.notify()?.open_conversation(&caller.actor, opening).await?;
    Ok((StatusCode::CREATED, Json(opened)).into_response())
}

/// A conversation of the caller.
async fn conversation(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
) -> ApiResult<Response> {
    let found = shared
        .notify()?
        .conversation(&caller.actor, id::<ConversationId>(&conversation)?)
        .await?;
    Ok(Json(found).into_response())
}

/// The messages of a conversation.
async fn messages(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
    Query(listing): Query<Listing>,
) -> ApiResult<Response> {
    let page = shared
        .notify()?
        .messages(
            &caller.actor,
            id::<ConversationId>(&conversation)?,
            &listing.page()?,
        )
        .await?;
    Ok(Json(page).into_response())
}

/// Sends a message.
async fn send(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
    Body(writing): Body<Writing>,
) -> ApiResult<Response> {
    let sent = shared
        .notify()?
        .send_message(
            &caller.actor,
            id::<ConversationId>(&conversation)?,
            &writing.body,
            &writing
                .files
                .iter()
                .copied()
                .map(kampus_files::FileId::from_uuid)
                .collect::<Vec<_>>(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(sent)).into_response())
}

/// Marks a conversation read.
async fn read(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .mark_conversation_read(&caller.actor, id::<ConversationId>(&conversation)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Mutes or unmutes a conversation.
async fn mute(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
    Body(muting): Body<Muting>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .mute(&caller.actor, id::<ConversationId>(&conversation)?, muting.muted)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leaves a group conversation.
async fn leave(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(conversation): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .leave(&caller.actor, id::<ConversationId>(&conversation)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deletes a message for the caller.
async fn delete_message(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(message): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .delete_message(&caller.actor, id::<MessageId>(&message)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The accounts the caller blocked.
async fn blocked(State(shared): State<Shared>, Extension(caller): Extension<Caller>) -> ApiResult<Response> {
    Ok(Json(shared.notify()?.blocked(&caller.actor).await?).into_response())
}

/// Blocks an account.
async fn block(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .block(&caller.actor, id::<PrincipalId>(&account)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes a block.
async fn unblock(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(account): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .notify()?
        .unblock(&caller.actor, id::<PrincipalId>(&account)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The accounts whose names are asked for.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Naming {
    /// The accounts, separated by commas.
    #[serde(default)]
    accounts: String,
}

/// The names of people the caller shares a conversation with.
async fn people(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(naming): Query<Naming>,
) -> ApiResult<Response> {
    let accounts = naming
        .accounts
        .split(',')
        .filter(|text| !text.trim().is_empty())
        .map(|text| id::<PrincipalId>(text.trim()))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(Json(shared.notify()?.people(&caller.actor, &accounts).await?).into_response())
}

/// A search of the people the caller may write to.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct Looking {
    /// What their name holds.
    #[serde(default)]
    q: String,
    /// How many at most.
    limit: Option<u32>,
}

/// The people the caller may write to.
async fn recipients(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Query(looking): Query<Looking>,
) -> ApiResult<Response> {
    let found = shared
        .notify()?
        .recipients(&caller.actor, &looking.q, looking.limit.unwrap_or(20))
        .await?;
    Ok(Json(found).into_response())
}
