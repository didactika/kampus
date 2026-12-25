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

//! Grading: what reaches the gradebook, what its author reads, and what is remembered of every change.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::support::site::{Course, Person, Site, site};
use super::world::{
    assignment, at, give_back, grade, hand_in, happened, learners, read, refused, save, work_of,
};

/// The grade records of a course.
async fn records(site: &Site, course: &Course) -> Value {
    let path = format!("/records/courses/{}/records", course.id);
    site.get(&site.admin, &path).await.ok().body
}

/// The first record of a course module among those of a course, wherever it is.
fn record_of(tree: &Value, module: &str) -> Option<String> {
    match tree {
        Value::Object(fields) if fields.values().any(|v| v == module) => {
            fields.get("id")?.as_str().map(str::to_owned)
        }
        Value::Object(fields) => fields.values().find_map(|v| record_of(v, module)),
        Value::Array(items) => items.iter().find_map(|v| record_of(v, module)),
        _ => None,
    }
}

/// A course with somebody who teaches it, somebody who learns in it and a piece of work of theirs.
async fn handed_in(site: &Site, name: &str, more: Value) -> (Course, Person, Person, String) {
    let course = site.course(name).await;
    let lea = learners(site, &course, &["lea"]).await.remove(0);
    let tess = site.person("tess").await;
    site.enrol(&course, "teacher", &[&tess]).await;
    let module = assignment(site, &course, more).await;
    hand_in(site, &module, &lea.session, "<p>The sea</p>").await.ok();
    (course, lea, tess, module)
}

#[tokio::test]
async fn a_grade_reaches_the_gradebook_and_its_author_and_every_change_is_remembered() {
    let site = site().await;
    let (course, lea, tess, module) = handed_in(&site, "G1", json!({ "max_grade": 10 })).await;
    let first = json!({ "value": "7.5", "feedback": "<p>Good <strong>start</strong></p>" });
    let graded = grade(&site, &module, &tess.session, (&lea, 0), first)
        .await
        .ok()
        .body;
    assert_eq!(
        (
            &graded["mark"]["value"],
            &graded["mark"]["by"]["name"],
            &graded["to_grade"]
        ),
        (&json!("7.5"), &json!("tess"), &json!(false))
    );
    let mine = read(&site, &module, &lea.session).await["mine"].clone();
    assert_eq!(
        (
            &mine["grade"]["value"],
            &mine["grade"]["feedback"],
            &mine["closed"]
        ),
        (
            &json!("7.5"),
            &json!("<p>Good <strong>start</strong></p>"),
            &json!("graded")
        )
    );
    let path = format!("/records/courses/{}/grades/{}", course.id, lea.id);
    let kept = site.get(&site.admin, &path).await.ok().body.to_string();
    assert!(kept.contains("7.5"), "{kept}");

    let stale = grade(&site, &module, &site.admin, (&lea, 0), json!({ "value": "1" })).await;
    refused(&stale, StatusCode::PRECONDITION_FAILED, "changed");
    let better = json!({ "value": "9" });
    grade(&site, &module, &site.admin, (&lea, 1), better).await.ok();
    let gone = grade(&site, &module, &tess.session, (&lea, 2), json!({}))
        .await
        .ok()
        .body;
    assert_eq!((&gone["mark"], &gone["to_grade"]), (&json!(null), &json!(true)));
    assert_eq!(
        happened(&gone),
        ["grade_removed", "graded", "graded", "handed_in"]
    );
    let changes: Vec<_> = gone["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| {
            (
                h["grade_before"].as_str(),
                h["grade_after"].as_str(),
                h["by"]["name"].as_str(),
            )
        })
        .take(3)
        .collect();
    assert_eq!(changes[0], (Some("9"), None, Some("tess")));
    assert_eq!((changes[1].0, changes[1].1), (Some("7.5"), Some("9")));
    assert_eq!(changes[2], (None, Some("7.5"), Some("tess")));
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["grade"],
        json!(null)
    );
    site.drop().await;
}

#[tokio::test]
async fn only_a_grade_of_the_assignment_is_given_and_only_to_whoever_hands_in() {
    let site = site().await;
    let (_, lea, tess, module) = handed_in(&site, "G2", json!({ "max_grade": 10 })).await;
    for value in ["10.01", "-1"] {
        let wrong = grade(
            &site,
            &module,
            &tess.session,
            (&lea, 0),
            json!({ "value": value }),
        )
        .await;
        refused(&wrong, StatusCode::UNPROCESSABLE_ENTITY, "grade_invalid");
    }
    let otto = site.person("otto").await;
    for person in [&otto, &tess] {
        let unknown = grade(
            &site,
            &module,
            &tess.session,
            (person, 0),
            json!({ "value": "5" }),
        )
        .await;
        refused(&unknown, StatusCode::NOT_FOUND, "person_unknown");
    }
    for session in [&lea.session, &otto.session] {
        let denied = grade(&site, &module, session, (&lea, 0), json!({ "value": "10" })).await;
        assert!(
            [StatusCode::FORBIDDEN, StatusCode::NOT_FOUND].contains(&denied.status),
            "{denied:?}"
        );
    }
    let denied = work_of(&site, &module, &lea.session, &lea).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn whoever_handed_nothing_in_may_be_graded_and_an_assignment_may_have_no_grade() {
    let site = site().await;
    let course = site.course("G3").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "max_grade": 0, "drafts": true })).await;
    let wrong = grade(&site, &module, &site.admin, (&lea, 0), json!({ "value": "5" })).await;
    refused(&wrong, StatusCode::UNPROCESSABLE_ENTITY, "grade_invalid");
    let said = json!({ "feedback": "<p>In class</p>" });
    let graded = grade(&site, &module, &site.admin, (&lea, 0), said)
        .await
        .ok()
        .body;
    assert_eq!(
        (&graded["state"], &graded["mark"]["feedback"]),
        (&json!(null), &json!("<p>In class</p>"))
    );
    let mine = read(&site, &module, &lea.session).await["mine"].clone();
    assert_eq!(
        (&mine["work"], &mine["closed"], &mine["grade"]["feedback"]),
        (&json!(null), &json!(null), &json!("<p>In class</p>")),
        "and they may still hand it in"
    );
    let schema = site.db.prefix().schema("activity_assignment");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {schema}.\"grade\" set graded_at = now() + interval '1 minute'"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    hand_in(&site, &module, &lea.session, "<p>One</p>").await.ok();
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(
        seen["to_grade"], true,
        "what comes after the grade waits for one, whatever the clock of the server that took it says"
    );
    site.drop().await;
}

#[tokio::test]
async fn a_hidden_grade_is_not_told_here_either_and_a_locked_one_does_not_change() {
    let site = site().await;
    let (course, lea, _, module) = handed_in(&site, "G4", json!({})).await;
    let given = json!({ "value": "80", "feedback": "<p>Good</p>" });
    grade(&site, &module, &site.admin, (&lea, 0), given).await.ok();
    let record = record_of(&records(&site, &course).await, &module).expect("it has a record");
    let path = format!("/records/records/{record}/grades/{}", lea.id);
    let hidden = json!({ "until": "2126-01-01T00:00:00Z" });
    site.put(&site.admin, &format!("{path}/hidden"), hidden)
        .await
        .ok();
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["grade"],
        json!(null)
    );
    site.call(Method::DELETE, &format!("{path}/hidden"), Some(&site.admin), None)
        .await
        .ok();
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["grade"]["value"],
        "80"
    );

    let other = json!({ "value": "95" });
    site.put(&site.admin, &format!("{path}/override"), other)
        .await
        .ok();
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(
        (&seen["mark"]["value"], &seen["mark"]["counts"]),
        (&json!("80"), &json!("95"))
    );
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["grade"]["value"],
        "95"
    );
    site.put(&site.admin, &format!("{path}/lock"), json!({}))
        .await
        .ok();
    let locked = grade(&site, &module, &site.admin, (&lea, 1), json!({ "value": "5" })).await;
    assert_eq!(
        (locked.status, locked.code()),
        (StatusCode::CONFLICT, "records.locked")
    );
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(seen["mark"]["value"], "80", "neither here");
    site.drop().await;
}

#[tokio::test]
async fn words_without_a_grade_are_read_by_their_author_unless_the_gradebook_hides_them() {
    let site = site().await;
    let (course, lea, tess, module) = handed_in(&site, "G5", json!({ "max_grade": 10 })).await;
    let said = json!({ "feedback": "<p>Tell me more of the sea</p>" });
    grade(&site, &module, &tess.session, (&lea, 0), said).await.ok();
    let told = async || read(&site, &module, &lea.session).await["mine"]["grade"].clone();
    let grade = told().await;
    assert_eq!(
        (&grade["value"], &grade["feedback"]),
        (&json!(null), &json!("<p>Tell me more of the sea</p>"))
    );
    let record = record_of(&records(&site, &course).await, &module).expect("it has a record");
    let hidden = format!("/records/records/{record}/grades/{}/hidden", lea.id);
    let until = json!({ "until": "2126-01-01T00:00:00Z" });
    site.put(&site.admin, &hidden, until).await.ok();
    assert_eq!(told().await, json!(null));
    site.drop().await;
}

#[tokio::test]
async fn only_the_work_that_was_read_is_graded_or_given_back() {
    let site = site().await;
    let (course, lea, tess, module) = handed_in(&site, "G6", json!({ "max_grade": 10 })).await;
    let read_first = work_of(&site, &module, &tess.session, &lea).await.ok().body["version"].clone();
    hand_in(&site, &module, &lea.session, "<p>The mountain</p>")
        .await
        .ok();
    let unread = json!({ "value": "9", "work_version": read_first });
    let old = grade(&site, &module, &tess.session, (&lea, 0), unread).await;
    refused(&old, StatusCode::PRECONDITION_FAILED, "changed");
    let back = at(&module, &format!("/submissions/{}/return", lea.id));
    let old = site
        .post(&tess.session, &back, json!({ "work_version": read_first }))
        .await;
    refused(&old, StatusCode::PRECONDITION_FAILED, "changed");
    let now = work_of(&site, &module, &tess.session, &lea).await.ok().body;
    assert_eq!(
        (&now["mark"], &now["work"]["text"]),
        (&json!(null), &json!("<p>The mountain</p>"))
    );
    let known = json!({ "value": "9", "work_version": now["version"] });
    grade(&site, &module, &tess.session, (&lea, 0), known).await.ok();

    let drafts = assignment(&site, &course, json!({ "max_grade": 10, "drafts": true })).await;
    let draft = async |version, text: &str| {
        save(&site, &drafts, &lea.session, version, json!({ "text": text }))
            .await
            .ok()
    };
    draft(0, "<p>One</p>").await;
    let unseen = work_of(&site, &drafts, &tess.session, &lea).await.ok().body;
    assert_eq!(unseen["version"], 0, "a draft is not shown");
    draft(1, "<p>Two</p>").await;
    let absent = json!({ "feedback": "<p>In class</p>", "work_version": 0 });
    grade(&site, &drafts, &tess.session, (&lea, 0), absent.clone())
        .await
        .ok();
    hand_in(&site, &drafts, &lea.session, "<p>Three</p>").await.ok();
    let late = grade(&site, &drafts, &tess.session, (&lea, 1), absent).await;
    refused(&late, StatusCode::PRECONDITION_FAILED, "changed");
    site.drop().await;
}

#[tokio::test]
async fn nobody_grades_nor_gives_back_their_own_work() {
    let site = site().await;
    let (course, lea, _, module) = handed_in(&site, "G7", json!({})).await;
    for permission in ["submissions.view", "grade"] {
        site.role_value(
            &course,
            "learner",
            &format!("activity_assignment.{permission}"),
            "allow",
        )
        .await;
    }
    assert_eq!(read(&site, &module, &lea.session).await["grades"], true);
    let own = grade(&site, &module, &lea.session, (&lea, 0), json!({ "value": "100" })).await;
    refused(&own, StatusCode::FORBIDDEN, "own_work");
    let own = give_back(&site, &module, &lea.session, &lea, "").await;
    refused(&own, StatusCode::FORBIDDEN, "own_work");
    let seen = work_of(&site, &module, &site.admin, &lea).await.ok().body;
    assert_eq!(
        (&seen["mark"], happened(&seen)),
        (&json!(null), vec!["handed_in"])
    );
    site.drop().await;
}
