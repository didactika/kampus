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

//! People talk: they start discussions, answer, and change or delete what they wrote.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{
    answers, at, deletes, edits, first, forum, learners, listed, messages, refused, said, say, sql, start,
    starts, texts,
};

#[tokio::test]
async fn somebody_starts_a_discussion_and_others_answer_in_order() {
    let site = site().await;
    let course = site.course("F1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &tom.session, ("One", None)).await;
    say(&site, &discussion, &site.admin, ("Two", None)).await;
    let deeper = say(&site, &discussion, &lea.session, ("One, a", Some(&one))).await;
    say(&site, &discussion, &tom.session, ("One, b", Some(&deeper))).await;
    assert_eq!(
        said(&site, &discussion, &lea.session).await,
        ["One", "One, a", "One, b", "Two"],
        "each followed by its answers"
    );
    let page = messages(&site, &discussion, &lea.session, "").await;
    assert_eq!(page["first"]["body"], "<p>About The exam</p>");
    let deepest = &page["items"][2];
    assert_eq!(
        (&deepest["under"], &deepest["parent"]),
        (&json!(one), &json!(deeper)),
        "it hangs from the first answer, whatever it answers"
    );
    assert_eq!(deepest["answers_to"]["name"], "lea", "{deepest}");
    assert_eq!(
        page["items"][1]["answers_to"],
        json!(null),
        "it is under what it answers"
    );
    let row = &listed(&site, &module, &lea.session).await["items"][0];
    assert_eq!((&row["answers"], &row["title"]), (&json!(4), &json!("The exam")));
    assert_eq!(row["last"]["author"]["name"], "tom");
    site.drop().await;
}

#[tokio::test]
async fn what_is_sent_twice_is_written_once() {
    let site = site().await;
    let course = site.course("F2").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let key = "018f0000-0000-7000-8000-00000000000a";
    let first = json!({ "title": "Once", "body": "<p>Hello</p>", "key": key });
    let path = at(&module, "/discussions");
    let one = site.post(&lea.session, &path, first.clone()).await.ok().body;
    let again = site.post(&lea.session, &path, first).await.ok().body;
    assert_eq!(one, again);
    let discussion = one[0].as_str().unwrap();
    let answer = json!({ "body": "<p>Me</p>", "key": "018f0000-0000-7000-8000-00000000000b" });
    let one = answers(&site, discussion, &lea.session, answer.clone())
        .await
        .ok()
        .id();
    assert_eq!(
        answers(&site, discussion, &lea.session, answer).await.ok().id(),
        one
    );
    assert_eq!(said(&site, discussion, &lea.session).await, ["Me"]);
    assert_eq!(listed(&site, &module, &lea.session).await["total"], 1);
    site.drop().await;
}

#[tokio::test]
async fn a_message_says_something_and_its_discussion_has_a_title() {
    let site = site().await;
    let course = site.course("F3").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let path = at(&module, "/discussions");
    for wrong in [
        json!({ "title": "  ", "body": "<p>Text</p>" }),
        json!({ "title": "Title", "body": "<p> </p>" }),
        json!({ "title": "x".repeat(256), "body": "<p>Text</p>" }),
        json!({ "title": "Title", "body": "x".repeat(100_001) }),
    ] {
        let answer = site.post(&lea.session, &path, wrong).await;
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "message_invalid");
    }
    let unsafe_text = json!({ "title": "Title", "body": "<p onclick=\"x()\">Hi</p><script>x()</script>" });
    let made = site.post(&lea.session, &path, unsafe_text).await.ok();
    let discussion = made.body[0].as_str().unwrap();
    assert_eq!(first(&site, discussion, &lea.session).await["body"], "<p>Hi</p>");
    let nowhere = answers(
        &site,
        discussion,
        &lea.session,
        json!({ "body": "<p>x</p>", "parent": discussion }),
    )
    .await;
    refused(&nowhere, StatusCode::NOT_FOUND, "message_not_found");
    site.drop().await;
}

#[tokio::test]
async fn somebody_changes_what_they_wrote_for_a_while_and_whoever_keeps_order_always() {
    let site = site().await;
    let course = site.course("F4").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let message = first(&site, &discussion, &lea.session).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let change = json!({ "title": "The two exams", "body": "<p>When are they?</p>" });
    let other = edits(&site, &message, &tom.session, 1, change.clone()).await;
    assert_eq!(other.status, StatusCode::FORBIDDEN);
    let changed = edits(&site, &message, &lea.session, 1, change.clone())
        .await
        .ok()
        .body;
    assert_eq!(changed["body"], "<p>When are they?</p>");
    assert!(changed["edited_at"].is_string());
    let stale = edits(&site, &message, &lea.session, 1, change.clone()).await;
    refused(&stale, StatusCode::PRECONDITION_FAILED, "changed");
    assert_eq!(
        listed(&site, &module, &tom.session).await["items"][0]["title"],
        "The two exams"
    );
    sql(
        &site,
        "message",
        "update {} set created_at = now() - interval '31 minutes'",
    )
    .await;
    let late = edits(&site, &message, &lea.session, 2, change.clone()).await;
    refused(&late, StatusCode::CONFLICT, "too_late");
    let read = first(&site, &discussion, &lea.session).await;
    assert_eq!(
        (&read["may_edit"], &read["may_delete"]),
        (&json!(false), &json!(false))
    );
    edits(&site, &message, &site.admin, 2, change).await.ok();
    site.drop().await;
}

#[tokio::test]
async fn a_message_with_answers_leaves_its_place_when_it_is_deleted() {
    let site = site().await;
    let course = site.course("F5").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &tom.session, ("One", None)).await;
    let under = say(&site, &discussion, &lea.session, ("Under", Some(&one))).await;
    let answered = deletes(&site, &one, &tom.session).await;
    refused(&answered, StatusCode::CONFLICT, "answered");
    assert_eq!(
        deletes(&site, &one, &lea.session).await.status,
        StatusCode::FORBIDDEN
    );
    deletes(&site, &one, &site.admin).await.ok();
    let page = messages(&site, &discussion, &lea.session, "").await;
    assert_eq!(texts(&page["items"], "body"), ["", "<p>Under</p>"]);
    assert_eq!(page["items"][0]["deleted"], true);
    assert_eq!(page["discussion"]["answers"], 1);
    let to_nobody = answers(
        &site,
        &discussion,
        &lea.session,
        json!({ "body": "<p>x</p>", "parent": one }),
    )
    .await;
    refused(&to_nobody, StatusCode::CONFLICT, "not_to_answer");
    deletes(&site, &under, &lea.session).await.ok();
    let page = messages(&site, &discussion, &lea.session, "").await;
    assert_eq!(page["items"], json!([]), "nothing is left to keep the place for");
    assert_eq!(page["discussion"]["answers"], 0);
    assert_eq!(page["discussion"]["last"]["author"]["name"], "lea");
    site.drop().await;
}

#[tokio::test]
async fn a_discussion_goes_with_the_message_that_starts_it() {
    let site = site().await;
    let course = site.course("F6").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let message = first(&site, &discussion, &lea.session).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    say(&site, &discussion, &tom.session, ("One", None)).await;
    let answered = deletes(&site, &message, &lea.session).await;
    refused(&answered, StatusCode::CONFLICT, "answered");
    deletes(&site, &message, &site.admin).await.ok();
    assert_eq!(listed(&site, &module, &lea.session).await["total"], 0);
    let gone = site
        .get(&lea.session, &super::world::of(&discussion, "/messages"))
        .await;
    refused(&gone, StatusCode::NOT_FOUND, "discussion_not_found");
    let alone = start(&site, &module, &lea.session, "Never mind").await;
    let message = first(&site, &alone, &lea.session).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    deletes(&site, &message, &lea.session).await.ok();
    assert_eq!(listed(&site, &module, &lea.session).await["total"], 0);
    site.drop().await;
}

#[tokio::test]
async fn whoever_may_not_write_reads() {
    let site = site().await;
    let course = site.course("F7").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &site.admin, "Welcome").await;
    for permission in ["activity_forum.discussion.start", "activity_forum.message.answer"] {
        site.role_value(&course, "learner", permission, "deny").await;
    }
    let read = super::world::read(&site, &module, &lea.session).await;
    assert_eq!(
        (&read["may_start"], &read["why_not"]),
        (&json!(false), &json!("activity_forum.not_yours_to_start"))
    );
    let page = messages(&site, &discussion, &lea.session, "").await;
    assert_eq!(page["discussion"]["may_answer"], false);
    let start = starts(&site, &module, &lea.session, "Mine").await;
    refused(&start, StatusCode::FORBIDDEN, "not_yours_to_start");
    let answer = answers(&site, &discussion, &lea.session, json!({ "body": "<p>x</p>" })).await;
    refused(&answer, StatusCode::FORBIDDEN, "not_yours_to_answer");
    site.drop().await;
}

#[tokio::test]
async fn an_answer_may_be_for_one_person_alone() {
    let site = site().await;
    let course = site.course("F8").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let private = json!({ "body": "<p>Between us</p>", "private": true });
    let not_theirs = answers(&site, &discussion, &tom.session, private.clone()).await;
    refused(&not_theirs, StatusCode::FORBIDDEN, "not_yours_to_answer");
    let made = answers(&site, &discussion, &site.admin, private).await.ok();
    assert_eq!(made.body["private_to"]["name"], "lea");
    assert_eq!(said(&site, &discussion, &lea.session).await, ["Between us"]);
    assert_eq!(said(&site, &discussion, &tom.session).await, [""; 0]);
    let row = &listed(&site, &module, &tom.session).await["items"][0];
    assert_eq!(
        (&row["answers"], &row["last"]["author"]["name"], &row["unread"]),
        (&json!(0), &json!("lea"), &json!(1)),
        "nothing tells the others that there is one"
    );
    let from_other = answers(
        &site,
        &discussion,
        &tom.session,
        json!({ "body": "<p>x</p>", "parent": made.id() }),
    )
    .await;
    refused(&from_other, StatusCode::NOT_FOUND, "message_not_found");
    let back = json!({ "body": "<p>x</p>", "parent": made.id() });
    let back = answers(&site, &discussion, &lea.session, back).await;
    refused(&back, StatusCode::CONFLICT, "not_to_answer");
    site.drop().await;
}
