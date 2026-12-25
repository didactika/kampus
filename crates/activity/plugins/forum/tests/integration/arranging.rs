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

//! Whoever keeps a forum in order puts a discussion first and closes it, and one closes by itself when nobody writes.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{answers, arranges, forum, learners, listed, refused, say, sql, start, titles};

#[tokio::test]
async fn a_discussion_goes_before_the_others() {
    let site = site().await;
    let course = site.course("A1").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let rules = start(&site, &module, &site.admin, "Rules").await;
    let old = start(&site, &module, &lea.session, "Old").await;
    start(&site, &module, &lea.session, "New").await;
    let denied = arranges(&site, &rules, &lea.session, json!({ "pinned": true })).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    let first = arranges(&site, &rules, &site.admin, json!({ "pinned": true }))
        .await
        .ok();
    assert_eq!(
        (&first.body["pinned"], &first.body["closed"]),
        (&json!(true), &json!(null))
    );
    assert_eq!(
        titles(&site, &module, &lea.session).await,
        ["Rules", "New", "Old"]
    );
    say(&site, &old, &lea.session, ("Again", None)).await;
    assert_eq!(
        titles(&site, &module, &lea.session).await,
        ["Rules", "Old", "New"]
    );
    site.drop().await;
}

#[tokio::test]
async fn nobody_writes_in_a_closed_discussion_but_whoever_may_close_it() {
    let site = site().await;
    let course = site.course("A2").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let closed = arranges(&site, &discussion, &site.admin, json!({ "closed": true }))
        .await
        .ok();
    assert_eq!(closed.body["closed"], "by_hand");
    let answer = json!({ "body": "<p>x</p>" });
    refused(
        &answers(&site, &discussion, &lea.session, answer.clone()).await,
        StatusCode::CONFLICT,
        "discussion_closed",
    );
    answers(&site, &discussion, &site.admin, answer.clone())
        .await
        .ok();
    arranges(&site, &discussion, &site.admin, json!({ "closed": false }))
        .await
        .ok();
    answers(&site, &discussion, &lea.session, answer).await.ok();
    site.drop().await;
}

#[tokio::test]
async fn a_discussion_nobody_writes_in_closes_by_itself() {
    let site = site().await;
    let course = site.course("A3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "idle_days": 2 })).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    sql(
        &site,
        "discussion",
        "update {} set last_at = now() - interval '3 days'",
    )
    .await;
    assert_eq!(
        listed(&site, &module, &lea.session).await["items"][0]["closed"],
        "idle"
    );
    let answer = json!({ "body": "<p>x</p>" });
    refused(
        &answers(&site, &discussion, &lea.session, answer.clone()).await,
        StatusCode::CONFLICT,
        "discussion_closed",
    );
    answers(&site, &discussion, &site.admin, answer.clone())
        .await
        .ok();
    answers(&site, &discussion, &lea.session, answer).await.ok();
    site.drop().await;
}
