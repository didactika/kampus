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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Handing work in: a draft, what is sent, taking it back, and what an assignment does not take.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::site;
use super::world::{
    WORK, assignment, at, give_back, grade, hand_in, happened, learners, read, refused, save, send, work_of,
};

#[tokio::test]
async fn a_learner_keeps_a_draft_hands_it_in_and_takes_it_back() {
    let site = site().await;
    let course = site.course("H1").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;

    let before = read(&site, &module, &lea.session).await;
    assert_eq!(before["mine"]["work"], json!(null));
    assert_eq!(
        (&before["mine"]["version"], &before["mine"]["closed"]),
        (&json!(0), &json!(null))
    );
    assert_eq!(
        (&before["counts"], &before["grades"]),
        (&json!(null), &json!(false))
    );

    let text = json!({ "text": "<p>The <strong>sea</strong> and<script>x</script></p>" });
    let kept = save(&site, &module, &lea.session, 0, text).await.ok().body;
    let work = &kept["mine"]["work"];
    assert_eq!(
        (&work["state"], &work["words"], &work["handed_in_at"]),
        (&json!("draft"), &json!(3), &json!(null))
    );
    assert_eq!(
        work["text"], "<p>The <strong>sea</strong> and</p>",
        "nothing in it runs"
    );
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(
        (&seen["state"], &seen["work"]),
        (&json!("draft"), &json!(null)),
        "a draft is said to be there and not shown"
    );

    let sent = hand_in(&site, &module, &lea.session, "<p>The sea</p>")
        .await
        .ok()
        .body;
    let mine = &sent["mine"];
    assert_eq!(
        (&mine["work"]["state"], &mine["closed"], &mine["may_take_back"]),
        (&json!("submitted"), &json!("handed_in"), &json!(true))
    );
    let more = save(&site, &module, &lea.session, 2, json!({ "text": "<p>More</p>" })).await;
    refused(&more, StatusCode::CONFLICT, "handed_in");
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(
        (&seen["work"]["text"], &seen["to_grade"]),
        (&json!("<p>The sea</p>"), &json!(true))
    );

    let back = site
        .post(&lea.session, &at(&module, "/work/take-back"), json!({}))
        .await
        .ok()
        .body;
    assert_eq!(
        (&back["mine"]["work"]["state"], &back["mine"]["closed"]),
        (&json!("draft"), &json!(null))
    );
    let again = site
        .post(&lea.session, &at(&module, "/work/take-back"), json!({}))
        .await;
    refused(&again, StatusCode::CONFLICT, "nothing_to_take_back");
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(happened(&seen), ["taken_back", "handed_in"]);
    assert_eq!(seen["history"][0]["by"]["name"], "lea");
    site.drop().await;
}

#[tokio::test]
async fn without_drafts_what_is_saved_is_handed_in_until_it_is_graded() {
    let site = site().await;
    let course = site.course("H2").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({})).await;
    for (version, text) in [(0, "<p>One</p>"), (1, "<p>Two</p>")] {
        let kept = save(&site, &module, &lea.session, version, json!({ "text": text })).await;
        let work = kept.ok().body["mine"]["work"].clone();
        assert_eq!(
            (&work["state"], &work["text"]),
            (&json!("submitted"), &json!(text))
        );
    }
    grade(&site, &module, &site.admin, (&lea, 0), json!({ "value": "80" }))
        .await
        .ok();
    let late = save(&site, &module, &lea.session, 2, json!({ "text": "<p>Three</p>" })).await;
    refused(&late, StatusCode::CONFLICT, "graded");
    let back = site
        .post(&lea.session, &at(&module, "/work/take-back"), json!({}))
        .await;
    refused(&back, StatusCode::CONFLICT, "graded");
    site.drop().await;
}

#[tokio::test]
async fn the_same_work_sent_twice_is_handed_in_once_and_an_old_version_changes_nothing() {
    let site = site().await;
    let course = site.course("H3").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let work = json!({ "text": "<p>The sea</p>", "hand_in": true });
    let first = save(&site, &module, &lea.session, 0, work.clone())
        .await
        .ok()
        .body;
    let second = save(&site, &module, &lea.session, 0, work).await.ok().body;
    assert_eq!(first["mine"], second["mine"]);
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(happened(&seen), ["handed_in"]);

    give_back(&site, &module, &site.admin, &lea, "Say more")
        .await
        .ok();
    let old = save(&site, &module, &lea.session, 1, json!({ "text": "<p>Old</p>" })).await;
    refused(&old, StatusCode::PRECONDITION_FAILED, "changed");
    let found = read(&site, &module, &lea.session).await;
    assert_eq!(found["mine"]["work"]["text"], "<p>The sea</p>");
    site.drop().await;
}

#[tokio::test]
async fn what_an_assignment_does_not_take_is_refused() {
    let site = site().await;
    let course = site.course("H4").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let strict = json!({
        "drafts": true, "max_files": 1, "max_words": 3, "file_kinds": ".pdf, docx", "declaration": true,
        "declaration_text": "It is mine",
    });
    let strict = assignment(&site, &course, strict).await;
    let only_files = assignment(&site, &course, json!({ "hand_in": "files" })).await;
    let only_text = assignment(&site, &course, json!({ "hand_in": "text" })).await;
    let mut files = Vec::new();
    for name in ["a.pdf", "b.PDF", "notes.txt"] {
        files.push(send(&site, &strict, &lea.session, WORK, name).await);
    }
    let send_it = |mut work: Value| {
        work["hand_in"] = json!(true);
        work
    };
    let own = |work: Value| {
        let mut work = send_it(work);
        work["declared"] = json!(true);
        work
    };
    for (module, work, code) in [
        (&strict, own(json!({})), "empty"),
        (&strict, own(json!({ "text": "<p> </p>" })), "empty"),
        (
            &strict,
            own(json!({ "text": "<p>one two three four</p>" })),
            "too_many_words",
        ),
        (
            &strict,
            send_it(json!({ "text": "<p>one</p>" })),
            "declaration_needed",
        ),
        (&strict, json!({ "files": files[..2] }), "too_many_files"),
        (&strict, json!({ "files": [files[2]] }), "file_kind"),
        (&only_files, json!({ "text": "<p>one</p>" }), "text_not_asked"),
        (&only_text, json!({ "files": [files[0]] }), "too_many_files"),
    ] {
        let answer = save(&site, module, &lea.session, 0, work).await;
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, code);
    }
    let found = read(&site, &strict, &lea.session).await;
    assert_eq!(found["mine"]["version"], 0, "nothing of it stays");
    assert_eq!(found["rules"]["file_kinds"], json!(["pdf", "docx"]));
    assert_eq!(found["rules"]["declaration"], "It is mine");

    let long = json!({ "text": "<p>one two three four</p>" });
    save(&site, &strict, &lea.session, 0, long).await.ok();
    let fine = own(json!({ "text": "<p>one two</p>", "files": [files[1]] }));
    let sent = save(&site, &strict, &lea.session, 1, fine).await.ok().body;
    let work = &sent["mine"]["work"];
    assert_eq!(
        (&work["declared"], &work["files"][0]["name"]),
        (&json!(true), &json!("b.PDF"))
    );
    site.drop().await;
}

#[tokio::test]
async fn what_is_given_back_is_open_again() {
    let site = site().await;
    let course = site.course("H5").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let nothing = give_back(&site, &module, &site.admin, &lea, "").await;
    refused(&nothing, StatusCode::CONFLICT, "nothing_to_return");
    hand_in(&site, &module, &lea.session, "<p>One</p>").await.ok();
    let given = give_back(&site, &module, &site.admin, &lea, " Say more ")
        .await
        .ok();
    assert_eq!(given.body["history"][0]["note"], "Say more");
    let found = read(&site, &module, &lea.session).await;
    let mine = &found["mine"];
    assert_eq!(
        (
            &mine["work"]["state"],
            &mine["work"]["returned_note"],
            &mine["closed"]
        ),
        (&json!("returned"), &json!("Say more"), &json!(null))
    );
    let kept = save(&site, &module, &lea.session, 2, json!({ "text": "<p>Two</p>" })).await;
    assert_eq!(
        kept.ok().body["mine"]["work"]["state"],
        "returned",
        "until it is handed in again"
    );
    let sent = hand_in(&site, &module, &lea.session, "<p>Two</p>")
        .await
        .ok()
        .body;
    assert_eq!(
        (
            &sent["mine"]["work"]["state"],
            &sent["mine"]["work"]["returned_note"]
        ),
        (&json!("submitted"), &json!(null))
    );
    site.drop().await;
}
