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

//! Nothing of the answers of others is told to whoever has not answered yet, whichever way they look, nor that there is
//! something written to one person alone.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::{Person, Site, site};
use super::world::{
    answers, arranges, at, edits, forum, gets, learners, listed, messages, of, read, refused, say, send, sql,
    start, texts,
};

/// Everything a forum answers to somebody who reads it, by the path asked for.
async fn everything(
    site: &Site,
    (module, course): (&str, &str),
    discussion: &str,
    who: &Person,
) -> Vec<(String, Value)> {
    let mut found = Vec::new();
    for path in [
        at(module, ""),
        at(module, "/discussions"),
        at(module, "/discussions?unread=true"),
        at(module, "/search?search=rayleigh"),
        at(module, "/search?search=blue"),
        of(discussion, "/messages"),
        of(discussion, "/messages?unread=true"),
        format!("/activities/courses/{course}/overview"),
        format!("/activities/course-modules/{module}"),
        format!("/activities/courses/{course}/course-modules"),
        format!("/progress/courses/{course}/my-progress"),
        "/notify/inbox".to_owned(),
        "/calendar/agenda?from=2020-01-01T00:00:00Z&to=2020-03-01T00:00:00Z".to_owned(),
    ] {
        let answer = site.get(&who.session, &path).await.ok();
        found.push((path, answer.body));
    }
    found
}

#[tokio::test]
async fn nothing_of_the_answers_is_told_to_whoever_has_not_answered() {
    let site = site().await;
    let course = site.course("W1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "kind": "questions" })).await;
    let discussion = start(&site, &module, &site.admin, "Why is it blue?").await;
    let other = start(&site, &module, &site.admin, "Why is it green?").await;
    let place = (module.as_str(), course.id.as_str());
    let before = everything(&site, place, &discussion, &tom).await;
    let file = send(&site, &module, &lea.session, "rayleigh.txt").await;
    let answer = json!({ "body": "<p>Rayleigh</p>", "files": [file] });
    let answer = answers(&site, &discussion, &lea.session, answer).await.ok().id();
    site.deliver_events().await;
    let after = everything(&site, place, &discussion, &tom).await;
    for ((path, before), (_, after)) in before.iter().zip(&after) {
        assert_eq!(after, before, "{path} is as it was before somebody answered");
    }
    let page = listed(&site, &module, &tom.session).await;
    assert_eq!(
        texts(&page["items"], "title"),
        ["Why is it green?", "Why is it blue?"],
        "their order tells nothing"
    );
    let row = &page["items"][1];
    assert_eq!(
        (&row["answers"], &row["last"], &row["unread"]),
        (&json!(null), &json!(null), &json!(1))
    );
    assert!(!gets(&site, &tom.session, &file).await, "nor its files");
    let there = messages(&site, &discussion, &tom.session, &format!("message={answer}")).await;
    assert_eq!(there["items"], json!([]));
    let path = format!("/activity_forum/messages/{answer}");
    let versions = site.get(&tom.session, &format!("{path}/versions")).await;
    refused(&versions, StatusCode::NOT_FOUND, "message_not_found");
    let change = json!({ "body": "<p>x</p>" });
    let change = edits(&site, &answer, &tom.session, 1, change).await;
    refused(&change, StatusCode::NOT_FOUND, "message_not_found");
    let to_it = json!({ "body": "<p>x</p>", "parent": answer });
    let to_it = answers(&site, &discussion, &tom.session, to_it).await;
    refused(&to_it, StatusCode::NOT_FOUND, "message_not_found");
    site.post(&tom.session, &at(&module, "/reading"), json!({}))
        .await
        .ok();
    say(&site, &discussion, &tom.session, ("The sea", None)).await;
    let row = &listed(&site, &module, &tom.session).await["items"][0];
    assert_eq!(
        (&row["title"], &row["answers"], &row["unread"]),
        (&json!("Why is it blue?"), &json!(2), &json!(1)),
        "what waited is still to be read"
    );
    assert!(gets(&site, &tom.session, &file).await);
    let found = site
        .get(&tom.session, &at(&module, "/search?search=rayleigh"))
        .await;
    assert_eq!(found.ok().body.as_array().unwrap().len(), 1);
    let still = listed(&site, &module, &tom.session).await;
    let still = still["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == other.as_str());
    assert_eq!(
        still.unwrap()["answers"],
        json!(null),
        "each question waits for its own"
    );
    site.drop().await;
}

#[tokio::test]
async fn nothing_tells_that_somebody_else_got_an_answer_alone() {
    let site = site().await;
    let course = site.course("W2").await;
    let [lea, tom, ana] = learners(&site, &course, ["lea", "tom", "ana"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &tom.session, ("One", None)).await;
    let place = (module.as_str(), course.id.as_str());
    let before = everything(&site, place, &discussion, &ana).await;
    let alone = json!({ "body": "<p>Between us</p>", "parent": one, "private": true });
    let alone = answers(&site, &discussion, &site.admin, alone).await.ok().id();
    site.deliver_events().await;
    let after = everything(&site, place, &discussion, &ana).await;
    for ((path, before), (_, after)) in before.iter().zip(&after) {
        assert_eq!(after, before, "{path} is as it was before");
    }
    let count = async |session: &str| listed(&site, &module, session).await["items"][0]["answers"].clone();
    assert_eq!(count(&ana.session).await, 1);
    assert_eq!(count(&tom.session).await, 2, "whoever got it counts it");
    assert_eq!(count(&site.admin).await, 2);
    say(&site, &discussion, &tom.session, ("Two", None)).await;
    say(&site, &discussion, &tom.session, ("Three", None)).await;
    let page = messages(&site, &discussion, &ana.session, "limit=1").await;
    let next = page["next"].as_str().unwrap().to_owned();
    let page = messages(&site, &discussion, &ana.session, &format!("limit=1&after={next}")).await;
    assert_eq!(texts(&page["items"], "body"), ["<p>Two</p>"]);
    assert_eq!(page["before"], 1, "the second of what they read");
    let page = messages(&site, &discussion, &tom.session, &format!("limit=2&after={next}")).await;
    assert_eq!(texts(&page["items"], "body"), ["<p>Between us</p>", "<p>Two</p>"]);
    let text = messages(&site, &discussion, &ana.session, "").await.to_string();
    assert!(
        !text.contains("\"number\"") && !text.contains("\"thread\""),
        "{text}"
    );
    super::world::deletes(&site, &one, &site.admin).await.ok();
    assert_eq!(
        super::world::said(&site, &discussion, &ana.session).await,
        ["Two", "Three"],
        "an empty place would tell of an answer they do not read"
    );
    assert_eq!(
        super::world::said(&site, &discussion, &tom.session).await,
        ["", "Between us", "Two", "Three"]
    );
    super::world::deletes(&site, &alone, &site.admin).await.ok();
    assert_eq!(count(&tom.session).await, 2);
    assert_eq!(read(&site, &module, &ana.session).await["unread"], 1);
    site.drop().await;
}

#[tokio::test]
async fn the_answers_wait_while_they_may_come() {
    let site = site().await;
    let course = site.course("W3").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({ "kind": "questions", "idle_days": 7 })).await;
    let discussion = start(&site, &module, &site.admin, "Why is it blue?").await;
    say(&site, &discussion, &lea.session, ("Rayleigh", None)).await;
    let waits = async || {
        let page = messages(&site, &discussion, &tom.session, "").await;
        page["discussion"]["answer_first"] == true && page["items"] == json!([])
    };
    assert!(waits().await);
    sql(
        &site,
        "discussion",
        "update {} set last_at = now() - interval '8 days'",
    )
    .await;
    assert!(!waits().await, "nobody answers it any more");
    sql(&site, "discussion", "update {} set last_at = now()").await;
    arranges(&site, &discussion, &site.admin, json!({ "closed": true }))
        .await
        .ok();
    assert!(!waits().await);
    site.drop().await;
}
