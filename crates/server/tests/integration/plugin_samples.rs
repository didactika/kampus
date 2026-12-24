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

//! The samples of installable plugins, from their code to the campus: they are built, signed, installed and used, as
//! the ones anyone writes are.

use std::path::Path;

use axum::http::{Method, StatusCode};
use kampus_sdk_tools::build;
use serde_json::{Value, json};

use crate::site::site;

/// Where plugins show things.
const PLUGINS: &str = "/api/v1/plugins";

/// The folder of a sample.
fn sample(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../samples/plugins")
        .join(name)
}

/// The texts of the items of the first list of a view.
fn items(view: &Value) -> Vec<&str> {
    let list = view["body"]
        .as_array()
        .unwrap()
        .iter()
        .find(|element| element["kind"] == "list")
        .unwrap();
    let items = list["items"].as_array().unwrap().iter();
    items.map(|item| item["text"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn the_sample_of_a_widget_keeps_the_reminders_of_each_person_on_their_home() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let package = build::package(&sample("widget_reminders"), Some(&key)).unwrap();
    let installed = site.installed(&admin, package).await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.body);

    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let me = site.get(&lea, "/identity/me").await;
    let scope = me.body["scope"].as_str().unwrap();
    let layout = format!("/api/v1/customise/scopes/{scope}/layouts/customise.dashboard");
    let placed = json!({ "placements": [{ "widget": "widget_reminders", "x": 0, "y": 0, "w": 4, "h": 4 }] });
    let placed = site
        .call(Method::PUT, &layout, Some(&lea), &[], Some(placed))
        .await;
    assert_eq!(placed.status, StatusCode::OK, "{}", placed.body);
    let at = placed.body["placements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["widget"] == "widget_reminders")
        .unwrap();

    let place = json!({ "page": "customise.dashboard", "scope": scope, "x": at["x"], "y": at["y"], "language": "es" });
    let add = format!("{PLUGINS}/widgets/widget_reminders/actions/add");
    let written =
        json!({ "place": place, "input": { "values": { "text": "Traer el libro" }, "input": null } });
    let added = site
        .call(Method::POST, &add, Some(&lea), &[], Some(written))
        .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.body);
    assert_eq!(items(&added.body["shown"]["view"]), ["Traer el libro"]);
    let empty = json!({ "place": place, "input": { "values": { "text": " " }, "input": null } });
    let empty = site.call(Method::POST, &add, Some(&lea), &[], Some(empty)).await;
    assert_eq!(empty.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(empty.body["fields"][0]["field"], "text");

    let view = format!(
        "{PLUGINS}/widgets/widget_reminders/view?page=customise.dashboard&scope={scope}&x={}&y={}&language=es",
        at["x"], at["y"]
    );
    let seen = site.call(Method::GET, &view, Some(&lea), &[], None).await;
    assert_eq!(seen.body["view"]["title"], "Recordatorios", "{}", seen.body);
    assert_eq!(items(&seen.body["view"]), ["Traer el libro"]);
    site.drop().await;
}

#[tokio::test]
async fn the_sample_of_a_local_plugin_takes_suggestions_and_shows_them_to_whoever_may() {
    let site = site().await;
    let admin = site.session("admin").await;
    let key = site.trusted_key(&admin).await;
    let package = build::package(&sample("local_suggestions"), Some(&key)).unwrap();
    let installed = site.installed(&admin, package).await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.body);

    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let pages = format!("{PLUGINS}/pages/local_suggestions");
    let said = json!({
        "address": { "path": "", "query": "" },
        "input": { "values": { "text": "More light in the library" }, "input": null },
    });
    let leave = format!("{pages}/index/actions/leave");
    let left = site.call(Method::POST, &leave, Some(&lea), &[], Some(said)).await;
    assert_eq!(left.status, StatusCode::OK, "{}", left.body);
    assert_eq!(left.body["message"]["tone"], "success");

    let all = format!("{pages}/all?language=en");
    let refused = site.call(Method::GET, &all, Some(&lea), &[], None).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let read = site.call(Method::GET, &all, Some(&admin), &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(items(&read.body["view"]), ["More light in the library"]);
    site.drop().await;
}
