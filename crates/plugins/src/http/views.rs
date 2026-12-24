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
// @package   kampus-plugins
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The routes of what plugins show: the widget at a place of a page, the pages of local plugins, what their actions
//! answer, and the names and icons of plugins the pages of the campus write themselves.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use kampus_access::ScopeId;
use kampus_common::{Error, FieldError, Result};
use kampus_identity::http::Caller;
use kampus_module::Operation;
use kampus_module::http::{ApiResult, Body as Sent, id};
use serde::Deserialize;
use serde_json::Value;

use super::Shared;
use crate::{Acted, Address, At, Names, Pressed, Reader, Shown};

/// The operations of the routes.
pub(super) const OPERATIONS: &[Operation] = &[
    Operation::get(
        "/widgets/{widget}/view",
        "What a widget shows at its place on a page (query `page`, `scope`, `x`, `y`, `language`, `time_zone`)",
    )
    .returns::<Shown>(),
    Operation::post(
        "/widgets/{widget}/actions/{action}",
        "Run an action of what a widget shows at its place on a page",
    )
    .body::<WidgetAction>()
    .returns::<Acted>(),
    Operation::get(
        "/pages/{plugin}/{page}",
        "What a page of a plugin shows (query `path`, what follows it in its address, `query`, `language`, `time_zone`)",
    )
    .returns::<Shown>(),
    Operation::post(
        "/pages/{plugin}/{page}/actions/{action}",
        "Run an action of what a page of a plugin shows",
    )
    .body::<PageAction>()
    .returns::<Acted>(),
    Operation::get(
        "/names/{language}",
        "The names and the icons of the installed plugins, with those of their settings, permissions, events and pages",
    )
    .returns::<Names>(),
];

/// The routes. What a plugin shows is for the person who looks at it: no API token carries it.
pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/widgets/{widget}/view", get(widget))
        .route("/widgets/{widget}/actions/{action}", post(widget_action))
        .route("/pages/{plugin}/{page}", get(page))
        .route("/pages/{plugin}/{page}/actions/{action}", post(page_action))
        .route("/names/{language}", get(names))
        .route_layer(axum::middleware::from_fn(kampus_access::http::person_only))
}

/// Where a widget is and how it is read.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(rename = "PluginWidgetPlace")]
struct WidgetPlace {
    /// The kind of page, such as `customise.dashboard`.
    page: String,
    /// The scope the page is of.
    scope: String,
    /// The column it starts at.
    x: u16,
    /// The row it starts at.
    y: u16,
    /// The language of the page.
    #[serde(default = "english")]
    language: String,
    /// The time zone of the reader.
    #[serde(default = "utc")]
    time_zone: String,
}

/// An action of a widget.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(rename = "PluginWidgetAction")]
struct WidgetAction {
    /// Where the widget is and how it is read.
    place: WidgetPlace,
    /// What the action receives.
    #[serde(default)]
    input: Value,
}

/// What follows a page of a plugin in its address, and how it is read.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(rename = "PluginPageAddress")]
struct PageAddress {
    /// What follows the page, such as `2027/january`.
    #[serde(default)]
    path: String,
    /// The query, as the browser writes it, such as `order=name`.
    #[serde(default)]
    query: String,
    /// The language of the page.
    #[serde(default = "english")]
    language: String,
    /// The time zone of the reader.
    #[serde(default = "utc")]
    time_zone: String,
}

/// An action of a page.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(rename = "PluginPageAction")]
struct PageAction {
    /// What follows the page in its address, and how it is read.
    address: PageAddress,
    /// What the action receives.
    #[serde(default)]
    input: Value,
}

/// The language of a page that says none.
fn english() -> String {
    "en".to_owned()
}

/// The time zone of a reader who says none.
fn utc() -> String {
    "UTC".to_owned()
}

/// Who asks, reading in a language and a time zone.
fn reader(caller: &Caller, language: String, time_zone: String) -> Reader {
    Reader {
        actor: caller.actor,
        campus: caller.campus,
        language,
        time_zone,
    }
}

impl WidgetPlace {
    /// The place, and who looks at it.
    fn read(self, caller: &Caller) -> ApiResult<(Reader, At)> {
        let scope: ScopeId = id(&self.scope)?;
        let at = At {
            page: self.page,
            scope,
            x: self.x,
            y: self.y,
        };
        Ok((reader(caller, self.language, self.time_zone), at))
    }
}

impl PageAddress {
    /// The address of a page, and who opens it.
    fn read(self, caller: &Caller, page: String) -> Result<(Reader, Address)> {
        let query = Query::<Vec<(String, String)>>::try_from_uri(
            &axum::http::Uri::builder()
                .path_and_query(format!("/?{}", self.query))
                .build()
                .map_err(|_| unread())?,
        )
        .map_err(|_| unread())?
        .0;
        let address = Address {
            page,
            path: self.path,
            query,
        };
        Ok((reader(caller, self.language, self.time_zone), address))
    }
}

/// The error of a query no browser writes.
fn unread() -> Error {
    Error::validation("plugins.request_invalid", vec![FieldError::new("query", "query")])
}

/// What a widget shows.
async fn widget(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(widget): Path<String>,
    Query(place): Query<WidgetPlace>,
) -> ApiResult<Json<Shown>> {
    let (reader, at) = place.read(&caller)?;
    Ok(Json(shared.plugins()?.widget_view(&reader, &widget, &at).await?))
}

/// Runs an action of a widget.
async fn widget_action(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((widget, action)): Path<(String, String)>,
    Sent(sent): Sent<WidgetAction>,
) -> ApiResult<Json<Acted>> {
    let (reader, at) = sent.place.read(&caller)?;
    let pressed = Pressed {
        action,
        input: sent.input,
    };
    let acted = shared
        .plugins()?
        .widget_act(&reader, &widget, &at, &pressed)
        .await?;
    Ok(Json(acted))
}

/// What a page of a plugin shows.
async fn page(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((plugin, page)): Path<(String, String)>,
    Query(address): Query<PageAddress>,
) -> ApiResult<Json<Shown>> {
    let (reader, address) = address.read(&caller, page)?;
    Ok(Json(
        shared.plugins()?.page_view(&reader, &plugin, &address).await?,
    ))
}

/// Runs an action of a page of a plugin.
async fn page_action(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path((plugin, page, action)): Path<(String, String, String)>,
    Sent(sent): Sent<PageAction>,
) -> ApiResult<Json<Acted>> {
    let (reader, address) = sent.address.read(&caller, page)?;
    let pressed = Pressed {
        action,
        input: sent.input,
    };
    let acted = shared
        .plugins()?
        .page_act(&reader, &plugin, &address, &pressed)
        .await?;
    Ok(Json(acted))
}

/// The names and the icons of plugins the pages of the campus show.
async fn names(
    State(shared): State<Shared>,
    Extension(caller): Extension<Caller>,
    Path(language): Path<String>,
) -> ApiResult<Json<Names>> {
    caller.signed_in()?;
    Ok(Json(shared.plugins()?.names(&language)))
}
