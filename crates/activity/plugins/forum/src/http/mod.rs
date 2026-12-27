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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of the forum: its discussions and their messages, what each person has read of them, and what whoever keeps
//! it in order does.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post, put};
use axum::{Extension, Json, Router};
use kampus_common::{Cursor, Error, FieldError, PageRequest, Result};
use kampus_courses::GroupId;
use kampus_identity::http::Caller;
use kampus_module::http::{ApiResult, Body, id, if_match};
use kampus_module::{Operation, ServiceContext};
use serde::Deserialize;
use uuid::Uuid;

use crate::service::{Answering, At, Changing, Listing, Starting, Through, Turn};
use crate::{Discussion, Discussions, Following, Forum, Forums, Found, Message, Messages, Told, Versions};

/// The operations of this plugin, in the order the contract lists them.
pub const OPERATIONS: &[&[Operation]] = &[&[
    Operation::get(
        "/forums/{id}",
        "A forum as the caller finds it, by its course module: whether they may start a discussion and for whom, and in how many there is something they have not read",
    )
    .returns::<Forum>(),
    Operation::get(
        "/forums/{id}/discussions",
        "The discussions of a forum, those that go first and then by their last message (query `group`, `unread`, `limit`, `after`)",
    )
    .returns::<Discussions>(),
    Operation::post(
        "/forums/{id}/discussions",
        "Start a discussion, or one for each of some groups; the same `key` again writes nothing new",
    )
    .body::<Starting>()
    .creates::<Vec<Uuid>>(),
    Operation::post(
        "/forums/{id}/reading",
        "Note that the caller has read everything of a forum",
    )
    .no_content(),
    Operation::get(
        "/forums/{id}/search",
        "The latest messages with every word of a search, up to fifty, among those the caller reads (query `search`)",
    )
    .returns::<Vec<Found>>(),
    Operation::get(
        "/discussions/{id}/messages",
        "The messages of a discussion, each followed by its answers (query `limit` and one of `after`, `before`, `message` for the page with one, or `unread` for the page with the first the caller has not read)",
    )
    .returns::<Messages>(),
    Operation::post(
        "/discussions/{id}/messages",
        "Answer in a discussion, to a message or to the one that starts it; the same `key` again writes nothing new",
    )
    .body::<Answering>()
    .creates::<Message>(),
    Operation::post(
        "/discussions/{id}/reading",
        "Note what of a discussion was shown to the caller",
    )
    .body::<Through>()
    .no_content(),
    Operation::put(
        "/forums/{id}/following",
        "Choose how much of a forum the caller is told of",
    )
    .body::<Choosing>()
    .returns::<Following>(),
    Operation::put(
        "/discussions/{id}/following",
        "Follow a discussion, or stop hearing of it",
    )
    .body::<Follows>()
    .no_content(),
    Operation::put(
        "/following",
        "Choose whether the caller is told of what happens in all their forums once a day, or as it happens",
    )
    .body::<Daily>()
    .no_content(),
    Operation::patch(
        "/discussions/{id}",
        "Put a discussion before the others or back among them, and close it or open it again",
    )
    .body::<Arranging>()
    .returns::<Discussion>(),
    Operation::put(
        "/messages/{id}",
        "Change a message, and the title of the discussion with the one that starts it (`If-Match` with its version)",
    )
    .body::<Changing>()
    .returns::<Message>(),
    Operation::get(
        "/messages/{id}/versions",
        "What a message was before each change, the latest first, for whoever keeps the forum in order (query `limit`, `after`)",
    )
    .returns::<Versions>(),
    Operation::delete(
        "/messages/{id}",
        "Delete a message, which leaves its place when it has answers; with the one that starts a discussion, all of it",
    )
    .no_content(),
]];

/// How a discussion is left.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arranging {
    /// Whether it goes before the others; as it is without it.
    #[serde(default)]
    pub pinned: Option<bool>,
    /// Whether it is closed; as it is without it.
    #[serde(default)]
    pub closed: Option<bool>,
}

/// How much of a forum somebody is told of.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Choosing {
    /// Of what.
    pub told: Told,
}

/// Whether somebody follows a discussion.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Follows {
    /// Whether they do.
    pub follows: bool,
}

/// How often somebody is told.
#[derive(Debug, Clone, Copy, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Daily {
    /// Whether it is once a day.
    pub daily: bool,
}

/// A page of discussions.
#[derive(Debug, Deserialize)]
struct DiscussionsQuery {
    /// Those of a group.
    group: Option<GroupId>,
    /// Those with something not read.
    #[serde(default)]
    unread: bool,
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many at most.
    limit: Option<u32>,
}

/// A page of messages.
#[derive(Debug, Deserialize)]
struct MessagesQuery {
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// Where the page ends, from the one after.
    before: Option<String>,
    /// A message the page has.
    message: Option<Uuid>,
    /// Whether it is the page with the first message that was not read.
    #[serde(default)]
    unread: bool,
    /// How many at most.
    limit: Option<u32>,
}

impl MessagesQuery {
    /// Which page it asks for.
    fn turn(&self) -> Result<Turn> {
        let cursor = |field: &str, text: &Option<String>| -> Result<Option<Cursor>> {
            text.as_deref()
                .map(|text| {
                    Cursor::decode(text).map_err(|_| {
                        Error::validation("common.page_invalid", vec![FieldError::new(field, "cursor")])
                    })
                })
                .transpose()
        };
        Ok(Turn {
            after: cursor("after", &self.after)?,
            before: cursor("before", &self.before)?,
            at: self
                .message
                .map(At::Message)
                .or_else(|| self.unread.then_some(At::Unread)),
        })
    }
}

/// A page of versions.
#[derive(Debug, Deserialize)]
struct VersionsQuery {
    /// Where the page starts, from the one before.
    after: Option<String>,
    /// How many at most.
    limit: Option<u32>,
}

/// What is searched.
#[derive(Debug, Deserialize)]
struct SearchQuery {
    /// The words.
    #[serde(default)]
    search: String,
}

/// What the routes share.
struct Shared {
    /// The service of this plugin.
    forums: Option<Forums>,
    /// Every service, for the conditions of an activity.
    context: ServiceContext,
}

impl Shared {
    /// The service of this plugin.
    fn forums(&self) -> Result<&Forums> {
        self.forums
            .as_ref()
            .ok_or_else(|| Error::internal("activity_forum.service_missing"))
    }
}

/// The routes of this plugin, under its name.
pub fn routes(context: &ServiceContext) -> Router {
    let shared = Arc::new(Shared {
        forums: context.service::<Forums>().ok(),
        context: context.clone(),
    });
    Router::new()
        .route("/forums/{id}", get(read))
        .route("/forums/{id}/discussions", get(discussions).post(start))
        .route("/forums/{id}/reading", post(read_all))
        .route("/forums/{id}/search", get(search))
        .route("/forums/{id}/following", put(follow))
        .route("/following", put(take_daily))
        .route("/discussions/{id}/following", put(follow_discussion))
        .route("/discussions/{id}", patch(arrange))
        .route("/discussions/{id}/messages", get(messages).post(answer))
        .route("/discussions/{id}/reading", post(note))
        .route("/messages/{id}", put(edit).delete(delete))
        .route("/messages/{id}/versions", get(versions))
        .with_state(shared)
}

/// The forum as the caller finds it.
async fn read(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<Json<Forum>> {
    let found = shared
        .forums()?
        .forum(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(Json(found))
}

/// A page of the discussions of a forum.
async fn discussions(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<DiscussionsQuery>,
) -> ApiResult<Json<Discussions>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let listing = Listing {
        group: query.group,
        unread: query.unread,
    };
    let found = shared
        .forums()?
        .discussions(&caller.actor, id(&module)?, (listing, &page), &shared.context)
        .await?;
    Ok(Json(found))
}

/// Starts a discussion.
async fn start(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(starting): Body<Starting>,
) -> ApiResult<(StatusCode, Json<Vec<Uuid>>)> {
    let made = shared
        .forums()?
        .start(&caller.actor, id(&module)?, &starting, &shared.context)
        .await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Notes that the caller has read everything.
async fn read_all(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .forums()?
        .read_all(&caller.actor, id(&module)?, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Finds what was written.
async fn search(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Query(query): Query<SearchQuery>,
) -> ApiResult<Json<Vec<Found>>> {
    let found = shared
        .forums()?
        .search(&caller.actor, id(&module)?, &query.search, &shared.context)
        .await?;
    Ok(Json(found))
}

/// A page of the messages of a discussion.
async fn messages(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(discussion): Path<String>,
    Query(query): Query<MessagesQuery>,
) -> ApiResult<Json<Messages>> {
    let limit = PageRequest::new(query.limit, None)?.limit();
    let found = shared
        .forums()?
        .messages(
            &caller.actor,
            id(&discussion)?,
            (&query.turn()?, limit),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Answers in a discussion.
async fn answer(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(discussion): Path<String>,
    Body(answering): Body<Answering>,
) -> ApiResult<(StatusCode, Json<Message>)> {
    let made = shared
        .forums()?
        .answer(&caller.actor, id(&discussion)?, &answering, &shared.context)
        .await?;
    Ok((StatusCode::CREATED, Json(made)))
}

/// Notes what of a discussion was shown to the caller.
async fn note(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(discussion): Path<String>,
    Body(shown): Body<Through>,
) -> ApiResult<StatusCode> {
    shared
        .forums()?
        .read(&caller.actor, id(&discussion)?, shown, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Chooses how much of a forum the caller is told of.
async fn follow(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(module): Path<String>,
    Body(choosing): Body<Choosing>,
) -> ApiResult<Json<Following>> {
    let found = shared
        .forums()?
        .follow(&caller.actor, id(&module)?, choosing.told, &shared.context)
        .await?;
    Ok(Json(found))
}

/// Follows a discussion or stops hearing of it.
async fn follow_discussion(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(discussion): Path<String>,
    Body(how): Body<Follows>,
) -> ApiResult<StatusCode> {
    shared
        .forums()?
        .follow_discussion(&caller.actor, id(&discussion)?, how.follows, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Chooses whether the caller is told once a day.
async fn take_daily(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Body(how): Body<Daily>,
) -> ApiResult<StatusCode> {
    shared.forums()?.take_daily(&caller.actor, how.daily).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leaves a discussion first or not, closed or not.
async fn arrange(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(discussion): Path<String>,
    Body(how): Body<Arranging>,
) -> ApiResult<Json<Discussion>> {
    let found = shared
        .forums()?
        .arrange(
            &caller.actor,
            id(&discussion)?,
            (how.pinned, how.closed),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// Changes a message.
async fn edit(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(message): Path<String>,
    headers: HeaderMap,
    Body(changing): Body<Changing>,
) -> ApiResult<Json<Message>> {
    let version = if_match(&headers)?;
    let found = shared
        .forums()?
        .edit(
            &caller.actor,
            id(&message)?,
            (&changing, version),
            &shared.context,
        )
        .await?;
    Ok(Json(found))
}

/// What a message was before each change.
async fn versions(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(message): Path<String>,
    Query(query): Query<VersionsQuery>,
) -> ApiResult<Json<Versions>> {
    let page = PageRequest::new(query.limit, query.after.as_deref())?;
    let found = shared
        .forums()?
        .versions(&caller.actor, id(&message)?, &page, &shared.context)
        .await?;
    Ok(Json(found))
}

/// Deletes a message.
async fn delete(
    State(shared): State<Arc<Shared>>,
    Extension(caller): Extension<Caller>,
    Path(message): Path<String>,
) -> ApiResult<StatusCode> {
    shared
        .forums()?
        .delete(&caller.actor, id(&message)?, &shared.context)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
