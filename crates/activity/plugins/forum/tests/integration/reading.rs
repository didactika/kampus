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

//! Everybody finds what they have not read: it is counted, the discussion opens there, and it moves on only with what
//! they were shown.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{
    at, forum, learners, listed, messages, of, read, reads, refused, say, start, texts, unread,
};

#[tokio::test]
async fn what_somebody_has_not_read_is_counted_until_they_are_shown_it() {
    let site = site().await;
    let course = site.course("R1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    say(&site, &discussion, &lea.session, ("One", None)).await;
    assert_eq!(
        unread(&site, &module, &lea.session).await,
        0,
        "their own are read"
    );
    assert_eq!(unread(&site, &module, &tom.session).await, 2);
    assert_eq!(read(&site, &module, &tom.session).await["unread"], 1);
    messages(&site, &discussion, &tom.session, "").await;
    assert_eq!(
        unread(&site, &module, &tom.session).await,
        2,
        "reading it is to be shown it"
    );
    reads(&site, &discussion, &tom.session).await;
    assert_eq!(unread(&site, &module, &tom.session).await, 0);
    assert_eq!(read(&site, &module, &tom.session).await["unread"], 0);
    say(&site, &discussion, &tom.session, ("Two", None)).await;
    assert_eq!(unread(&site, &module, &lea.session).await, 1);
    assert_eq!(unread(&site, &module, &tom.session).await, 0);
    site.drop().await;
}

#[tokio::test]
async fn a_discussion_opens_at_the_first_message_somebody_has_not_read() {
    let site = site().await;
    let course = site.course("R2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    for text in ["1", "2", "3", "4", "5"] {
        say(&site, &discussion, &lea.session, (text, None)).await;
    }
    let page = messages(&site, &discussion, &tom.session, "limit=2&unread=true").await;
    assert_eq!(texts(&page["items"], "body"), ["<p>1</p>", "<p>2</p>"]);
    let shown = json!({ "through": page["items"][1]["id"] });
    site.post(&tom.session, &of(&discussion, "/reading"), shown)
        .await
        .ok();
    assert_eq!(unread(&site, &module, &tom.session).await, 3);
    let page = messages(&site, &discussion, &tom.session, "limit=2&unread=true").await;
    assert_eq!(texts(&page["items"], "body"), ["<p>3</p>", "<p>4</p>"]);
    assert_eq!(page["items"][0]["unread"], true);
    let next = page["next"].as_str().unwrap();
    let last = messages(&site, &discussion, &tom.session, &format!("limit=2&after={next}")).await;
    assert_eq!(texts(&last["items"], "body"), ["<p>5</p>"]);
    assert_eq!(last["next"], json!(null));
    let previous = page["previous"].as_str().unwrap();
    let before = messages(
        &site,
        &discussion,
        &tom.session,
        &format!("limit=2&before={previous}"),
    )
    .await;
    assert_eq!(texts(&before["items"], "body"), ["<p>1</p>", "<p>2</p>"]);
    assert_eq!(before["previous"], json!(null));
    let sent_to = last["items"][0]["id"].as_str().unwrap();
    let there = messages(
        &site,
        &discussion,
        &tom.session,
        &format!("limit=2&message={sent_to}"),
    )
    .await;
    assert_eq!(texts(&there["items"], "body"), ["<p>5</p>"]);
    let wrong = site
        .get(&tom.session, &of(&discussion, "/messages?after=nonsense"))
        .await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    site.drop().await;
}

#[tokio::test]
async fn what_was_not_shown_is_still_to_be_read() {
    let site = site().await;
    let course = site.course("R3").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    let one = say(&site, &discussion, &lea.session, ("One", None)).await;
    reads(&site, &discussion, &tom.session).await;
    say(&site, &discussion, &lea.session, ("Two", None)).await;
    say(&site, &discussion, &lea.session, ("Three", None)).await;
    let under = say(&site, &discussion, &lea.session, ("Under one", Some(&one))).await;
    let shown = json!({ "from": under, "through": under });
    site.post(&tom.session, &of(&discussion, "/reading"), shown)
        .await
        .ok();
    assert_eq!(
        unread(&site, &module, &tom.session).await,
        3,
        "what came before what was shown is still there"
    );
    reads(&site, &discussion, &tom.session).await;
    let again = json!({ "through": one });
    site.post(&tom.session, &of(&discussion, "/reading"), again)
        .await
        .ok();
    assert_eq!(
        unread(&site, &module, &tom.session).await,
        0,
        "it never goes back"
    );
    site.drop().await;
}

#[tokio::test]
async fn everything_is_read_at_once() {
    let site = site().await;
    let course = site.course("R4").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let module = forum(&site, &course, json!({})).await;
    for title in ["A", "B", "C"] {
        start(&site, &module, &lea.session, title).await;
    }
    assert_eq!(read(&site, &module, &tom.session).await["unread"], 3);
    let page = site
        .get(&tom.session, &at(&module, "/discussions?unread=true&limit=2"))
        .await
        .ok()
        .body;
    assert_eq!(
        (texts(&page["items"], "title"), &page["total"]),
        (vec!["C".into(), "B".into()], &json!(3))
    );
    let next = page["next"].as_str().unwrap();
    let page = site
        .get(
            &tom.session,
            &at(&module, &format!("/discussions?unread=true&limit=2&after={next}")),
        )
        .await
        .ok()
        .body;
    assert_eq!(texts(&page["items"], "title"), ["A"]);
    site.post(&tom.session, &at(&module, "/reading"), json!({}))
        .await
        .ok();
    assert_eq!(read(&site, &module, &tom.session).await["unread"], 0);
    let page = site
        .get(&tom.session, &at(&module, "/discussions?unread=true"))
        .await
        .ok()
        .body;
    assert_eq!(page["items"], json!([]));
    site.drop().await;
}

#[tokio::test]
async fn whoever_is_not_in_the_course_reads_nothing() {
    let site = site().await;
    let course = site.course("R5").await;
    let [lea] = learners(&site, &course, ["lea"]).await;
    let otto = site.person("otto").await;
    let module = forum(&site, &course, json!({})).await;
    let discussion = start(&site, &module, &lea.session, "The exam").await;
    for path in [
        at(&module, ""),
        at(&module, "/discussions"),
        at(&module, "/search?search=exam"),
        of(&discussion, "/messages"),
    ] {
        let answer = site.get(&otto.session, &path).await;
        assert!(
            [StatusCode::NOT_FOUND, StatusCode::FORBIDDEN].contains(&answer.status),
            "{path}: {answer:?}"
        );
    }
    let unknown = site
        .get(
            &lea.session,
            &of("018f0000-0000-7000-8000-000000000001", "/messages"),
        )
        .await;
    refused(&unknown, StatusCode::NOT_FOUND, "discussion_not_found");
    let _ = listed(&site, &module, &lea.session).await;
    site.drop().await;
}
