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

//! What each kind of forum is: announcements only whoever leads writes, questions whose answers are read after answering,
//! and one discussion.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{
    answers, arranges, at, forum, learners, listed, messages, read, refused, said, say, start, starts, texts,
    unread,
};

#[tokio::test]
async fn announcements_are_written_by_whoever_leads_and_answered_when_it_says_so() {
    let site = site().await;
    let course = site.course("K1").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "kind": "announcements" })).await;
    refused(
        &starts(&site, &module, &lea.session, "Mine").await,
        StatusCode::FORBIDDEN,
        "not_yours_to_start",
    );
    let discussion = start(&site, &module, &site.admin, "Welcome").await;
    let answer = json!({ "body": "<p>Thanks</p>" });
    refused(
        &answers(&site, &discussion, &lea.session, answer.clone()).await,
        StatusCode::CONFLICT,
        "not_answered",
    );
    site.change(&module, json!({ "settings": { "answered_announcements": true } }))
        .await
        .ok();
    answers(&site, &discussion, &lea.session, answer).await.ok();
    site.drop().await;
}

#[tokio::test]
async fn the_answers_to_a_question_are_read_after_answering_it() {
    let site = site().await;
    let course = site.course("K2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "kind": "questions" })).await;
    let discussion = start(&site, &module, &site.admin, "Why is it blue?").await;
    let theirs = say(&site, &discussion, &lea.session, ("Rayleigh", None)).await;
    let page = messages(&site, &discussion, &tom.session, "").await;
    assert_eq!(page["items"], json!([]), "they wait");
    assert_eq!(page["discussion"]["answer_first"], true);
    assert_eq!(page["discussion"]["answers"], json!(null));
    assert_eq!(
        unread(&site, &module, &tom.session).await,
        1,
        "the question alone"
    );
    let found = at(&module, "/search?search=rayleigh");
    assert_eq!(site.get(&tom.session, &found).await.ok().body, json!([]));
    let to_it = json!({ "body": "<p>x</p>", "parent": theirs });
    refused(
        &answers(&site, &discussion, &tom.session, to_it).await,
        StatusCode::NOT_FOUND,
        "message_not_found",
    );
    assert_eq!(
        said(&site, &discussion, &site.admin).await,
        ["Rayleigh"],
        "whoever leads reads them"
    );
    say(&site, &discussion, &tom.session, ("The sea", None)).await;
    assert_eq!(
        said(&site, &discussion, &tom.session).await,
        ["Rayleigh", "The sea"]
    );
    let found = site.get(&tom.session, &found).await.ok().body;
    assert_eq!(found.as_array().unwrap().len(), 1);
    site.drop().await;
}

#[tokio::test]
async fn the_answers_to_a_question_nobody_may_answer_any_more_are_read_by_all() {
    let site = site().await;
    let course = site.course("K3").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "kind": "questions" })).await;
    let discussion = start(&site, &module, &site.admin, "Why is it blue?").await;
    say(&site, &discussion, &lea.session, ("Rayleigh", None)).await;
    arranges(&site, &discussion, &site.admin, json!({ "closed": true }))
        .await
        .ok();
    assert_eq!(said(&site, &discussion, &tom.session).await, ["Rayleigh"]);
    arranges(&site, &discussion, &site.admin, json!({ "closed": false }))
        .await
        .ok();
    assert_eq!(said(&site, &discussion, &tom.session).await, [""; 0]);
    site.change(
        &module,
        json!({ "settings": { "closes_at": "2026-01-01T00:00:00Z" } }),
    )
    .await
    .ok();
    assert_eq!(said(&site, &discussion, &tom.session).await, ["Rayleigh"]);
    site.drop().await;
}

#[tokio::test]
async fn a_forum_may_be_one_discussion() {
    let site = site().await;
    let course = site.course("K4").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "kind": "single" })).await;
    let found = read(&site, &module, &lea.session).await;
    let discussion = found["main"][0]["discussion"].as_str().unwrap().to_owned();
    assert_eq!(
        read(&site, &module, &tom.session).await["main"],
        found["main"],
        "the same for all"
    );
    refused(
        &starts(&site, &module, &site.admin, "Another").await,
        StatusCode::CONFLICT,
        "one_discussion",
    );
    let one = say(&site, &discussion, &lea.session, ("One", None)).await;
    say(&site, &discussion, &tom.session, ("Under", Some(&one))).await;
    let page = messages(&site, &discussion, &tom.session, "").await;
    assert_eq!(
        page["first"],
        json!(null),
        "what it is about is said by the activity"
    );
    assert_eq!(texts(&page["items"], "body"), ["<p>One</p>", "<p>Under</p>"]);
    assert_eq!(page["discussion"]["answers"], 2);
    assert_eq!(read(&site, &module, &tom.session).await["unread"], 1);
    assert_eq!(
        listed(&site, &module, &lea.session).await["total"],
        0,
        "it is not in a list of one"
    );
    refused(
        &arranges(&site, &discussion, &site.admin, json!({ "pinned": true })).await,
        StatusCode::CONFLICT,
        "one_discussion",
    );
    site.drop().await;
}

#[tokio::test]
async fn a_forum_with_something_written_does_not_become_one_discussion() {
    let site = site().await;
    let course = site.course("K5").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({ "kind": "single" })).await;
    read(&site, &module, &lea.session).await;
    let kind = async |kind: &str| {
        site.change(&module, json!({ "settings": { "kind": kind } }))
            .await
    };
    kind("discussions").await.ok();
    start(&site, &module, &lea.session, "The exam").await;
    refused(&kind("single").await, StatusCode::CONFLICT, "kind_fixed");
    kind("questions").await.ok();
    site.drop().await;
}
