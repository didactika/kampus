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

//! What was changed says so, for as long as each scope lets people change it, and whoever keeps order reads what it was.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{deletes, edits, first, forum, learners, messages, refused, say, sql, start};

/// The setting with the minutes.
const MINUTES: &str = "activity_forum.edit_minutes";

#[tokio::test]
async fn whoever_keeps_order_reads_what_a_message_was() {
    let site = site().await;
    let course = site.course("V1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let message = first(&site, &discussion, &lea.session).await;
    assert_eq!(message["edited_at"], json!(null));
    let message = message["id"].as_str().unwrap();
    let change = |n: i32| json!({ "title": format!("Exam {n}"), "body": format!("<p>{n}</p>") });
    edits(&site, message, &lea.session, 1, change(1)).await.ok();
    let read = first(&site, &discussion, &tom.session).await;
    assert!(read["edited_at"].is_string(), "it says that it changed: {read}");
    assert_eq!(read["edited_by"], json!(null), "by its author");
    edits(&site, message, &site.admin, 2, change(2)).await.ok();
    let read = first(&site, &discussion, &tom.session).await;
    assert!(
        read["edited_by"]["name"].is_string(),
        "and by whom: {read}"
    );
    let path = format!("/activity_forum/messages/{message}/versions");
    for session in [&lea.session, &tom.session] {
        assert_eq!(site.get(session, &path).await.status, StatusCode::FORBIDDEN);
    }
    let page = site.get(&site.admin, &format!("{path}?limit=1")).await.ok().body;
    assert_eq!(
        (&page["items"][0]["title"], &page["items"][0]["body"]),
        (&json!("Exam 1"), &json!("<p>1</p>"))
    );
    assert_eq!(page["items"][0]["author"]["name"], "lea");
    let next = page["next"].as_str().unwrap();
    let page = site
        .get(&site.admin, &format!("{path}?limit=1&after={next}"))
        .await
        .ok()
        .body;
    assert_eq!(page["items"][0]["title"], "The exam");
    assert_eq!(page["next"], json!(null));
    let wrong = site.get(&site.admin, &format!("{path}?after=bm8")).await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    site.drop().await;
}

#[tokio::test]
async fn nothing_is_left_of_what_a_deleted_message_was() {
    let site = site().await;
    let course = site.course("V2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &tom.session, ("One", None)).await;
    edits(&site, &one, &tom.session, 1, json!({ "body": "<p>Uno</p>" }))
        .await
        .ok();
    say(&site, &discussion, &lea.session, ("Under", Some(&one))).await;
    deletes(&site, &one, &site.admin).await.ok();
    let path = format!("/activity_forum/messages/{one}/versions");
    assert_eq!(site.get(&site.admin, &path).await.ok().body["items"], json!([]));
    site.drop().await;
}

#[tokio::test]
async fn the_minutes_to_change_a_message_come_down_the_scopes() {
    let site = site().await;
    let course = site.course("V3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &lea.session, ("One", None)).await;
    sql(
        &site,
        "message",
        "update {} set created_at = now() - interval '20 minutes'",
    )
    .await;
    let may = async || messages(&site, &discussion, &lea.session, "").await["items"][0]["may_edit"] == true;
    assert!(may().await, "half an hour where nobody says");
    site.setting(&site.admin, MINUTES, json!(10)).await.ok();
    assert!(!may().await, "the campus says");
    let change = json!({ "body": "<p>Uno</p>" });
    let late = edits(&site, &one, &lea.session, 1, change.clone()).await;
    refused(&late, StatusCode::CONFLICT, "too_late");
    site.setting_at(&site.admin, &course.scope, MINUTES, json!(60))
        .await
        .ok();
    assert!(may().await, "the course says otherwise");
    edits(&site, &one, &lea.session, 1, change).await.ok();
    let theirs = site
        .setting_at(&lea.session, &course.scope, MINUTES, json!(5))
        .await;
    assert!(theirs.status.is_client_error(), "{theirs:?}");
    site.drop().await;
}
