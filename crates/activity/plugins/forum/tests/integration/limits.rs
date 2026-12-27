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

//! Until when people write and how much: the date a forum closes, one discussion each, and some messages in some hours.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{answers, forum, learners, read, refused, say, sql, start, starts};

#[tokio::test]
async fn a_forum_is_read_and_not_written_after_it_closes() {
    let site = site().await;
    let course = site.course("L1").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    site.change(
        &module,
        json!({ "settings": { "closes_at": "2026-01-01T00:00:00Z" } }),
    )
    .await
    .ok();
    let found = read(&site, &module, &lea.session).await;
    assert_eq!(found["why_not"], "activity_forum.closed");
    refused(
        &starts(&site, &module, &lea.session, "Late").await,
        StatusCode::CONFLICT,
        "closed",
    );
    refused(
        &answers(&site, &discussion, &lea.session, json!({ "body": "<p>x</p>" })).await,
        StatusCode::CONFLICT,
        "closed",
    );
    say(&site, &discussion, &site.admin, ("The last word", None)).await;
    site.drop().await;
}

#[tokio::test]
async fn each_person_may_start_one_discussion() {
    let site = site().await;
    let course = site.course("L2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "one_each": true })).await;
    start(&site, &module, &lea.session, "Mine").await;
    let found = read(&site, &module, &lea.session).await;
    assert_eq!(found["why_not"], "activity_forum.already_started");
    refused(
        &starts(&site, &module, &lea.session, "Another").await,
        StatusCode::CONFLICT,
        "already_started",
    );
    start(&site, &module, &tom.session, "Mine too").await;
    start(&site, &module, &site.admin, "One").await;
    start(&site, &module, &site.admin, "Two").await;
    site.drop().await;
}

#[tokio::test]
async fn somebody_writes_some_messages_in_some_hours() {
    let site = site().await;
    let course = site.course("L3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "limit_messages": 2, "limit_hours": 1 })).await;
    let discussion = start(&site, &module, &lea.session, "One").await;
    say(&site, &discussion, &lea.session, ("Two", None)).await;
    let found = read(&site, &module, &lea.session).await;
    assert_eq!(found["limit"], json!({ "messages": 2, "hours": 1, "left": 0 }));
    assert_eq!(found["may_start"], false);
    let three = json!({ "body": "<p>Three</p>" });
    let answer = answers(&site, &discussion, &lea.session, three.clone()).await;
    refused(&answer, StatusCode::CONFLICT, "limit_reached");
    assert_eq!(read(&site, &module, &site.admin).await["limit"], json!(null));
    sql(
        &site,
        "message",
        "update {} set created_at = now() - interval '61 minutes'",
    )
    .await;
    answers(&site, &discussion, &lea.session, three).await.ok();
    site.drop().await;
}

#[tokio::test]
async fn an_archived_course_is_read_and_not_written() {
    let site = site().await;
    let course = site.course("L4").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let path = format!("/courses/courses/{}", course.id);
    let there = site.get(&site.admin, &path).await.ok();
    let version = there.headers["etag"].to_str().unwrap().trim_matches('"');
    let version = json!(version.parse::<i64>().unwrap());
    let archived = json!({ "to": "archived" });
    site.put_version(&site.admin, &format!("{path}/state"), &version, archived)
        .await
        .ok();
    for session in [&lea.session, &site.admin] {
        let found = read(&site, &module, session).await;
        assert_eq!(
            (&found["may_start"], &found["rights"]["manage"]),
            (&json!(false), &json!(false))
        );
        let answer = answers(&site, &discussion, session, json!({ "body": "<p>x</p>" })).await;
        assert!(answer.status.is_client_error(), "{answer:?}");
    }
    site.drop().await;
}
