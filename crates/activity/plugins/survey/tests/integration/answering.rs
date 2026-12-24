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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Answering: what is asked to each person, what is an answer, what is kept until it is sent, and what nobody can tell
//! of an anonymous one.

use serde_json::{Value, json};
use sqlx::Row;

use super::support::site::{Site, site};
use super::world::{
    CAME, CHANGE, HOURS, LIKED, RATED, came, learners, option, problems, read, refused, respond, stayed,
    survey,
};

/// The rows of a table of the survey, as they are.
async fn rows(site: &Site, table: &str) -> Vec<Value> {
    let schema = site.db.prefix().schema("activity_survey");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "select to_jsonb(t) as kept from {schema}.\"{table}\" t"
    )))
    .fetch_all(site.db.pool())
    .await
    .unwrap()
    .iter()
    .map(|row| row.get("kept"))
    .collect()
}

#[tokio::test]
async fn what_was_not_asked_is_not_kept_and_what_was_has_to_be_an_answer() {
    let site = site().await;
    let course = site.course("A1").await;
    let people = learners(&site, &course, &["lea", "max"]).await;
    let module = survey(&site, &course, json!({ "anonymous": false })).await;
    let lea = &people[0].session;

    let nothing = respond(&site, &module, lea, json!([])).await;
    assert_eq!(refused(&nothing), (422, "activity_survey.answers_invalid"));
    assert_eq!(problems(&nothing), [(CAME.to_owned(), "required".to_owned())]);
    let wrong = json!([
        { "question": CAME, "options": [option(CAME, 1), option(CAME, 2)] },
        { "question": RATED, "options": [option(LIKED, 1)] },
        { "question": HOURS, "number": "25" },
        { "question": CHANGE, "text": "x".repeat(501) },
    ]);
    let wrong = respond(&site, &module, lea, wrong).await;
    assert_eq!(
        problems(&wrong),
        [
            (CAME.to_owned(), "one_of".to_owned()),
            (LIKED.to_owned(), "required".to_owned()),
            (RATED.to_owned(), "one_of".to_owned()),
            (HOURS.to_owned(), "range".to_owned()),
            (CHANGE.to_owned(), "max_length".to_owned()),
        ]
    );

    let mut answers = stayed();
    let liked = json!({ "question": LIKED, "options": [option(LIKED, 1)] });
    answers.as_array_mut().unwrap().push(liked);
    let found = respond(&site, &module, lea, answers).await.ok().body;
    assert_eq!(
        found["mine"].as_array().unwrap().len(),
        1,
        "only what they were asked: {found}"
    );
    assert_eq!((&found["times"], &found["may_answer"]), (&json!(1), &json!(true)));

    let found = respond(&site, &module, lea, came(&[1, 2], 2, "1.5", " A map "))
        .await
        .ok()
        .body;
    assert_eq!(found["times"], 1, "it takes the place of the one before");
    assert_eq!(found["mine"][3]["number"], "1.5");
    assert_eq!(found["mine"][4]["text"], "A map");
    assert_eq!(rows(&site, "response").await.len(), 1);
    let untouched = read(&site, &module, &people[1].session, "").await;
    assert_eq!((&untouched["times"], &untouched["mine"]), (&json!(0), &json!([])));
    site.drop().await;
}

#[tokio::test]
async fn an_anonymous_response_has_no_person_and_no_moment_and_cannot_be_changed() {
    let site = site().await;
    let course = site.course("A2").await;
    let people = learners(&site, &course, &["lea"]).await;
    let module = survey(&site, &course, json!({})).await;
    let lea = &people[0].session;
    let draft = format!("/activity_survey/surveys/{module}/draft");
    let written = json!({ "answers": [{ "question": CHANGE, "text": "The door" }] });
    site.put(lea, &draft, written).await.ok();
    let found = read(&site, &module, lea, "").await;
    assert_eq!(found["mine"][0]["text"], "The door");
    assert!(found["draft_at"].is_string());

    respond(&site, &module, lea, came(&[1], 3, "2", "The door"))
        .await
        .ok();
    let kept = rows(&site, "response").await;
    assert_eq!(
        (&kept[0]["account_id"], &kept[0]["submitted_at"]),
        (&json!(null), &json!(null))
    );
    assert_eq!(
        kept[0]["id"].as_str().unwrap().as_bytes()[14],
        b'4',
        "an identifier without a moment"
    );
    assert!(
        rows(&site, "draft").await.is_empty(),
        "what was written goes when it is sent"
    );
    let part = &rows(&site, "participation").await[0];
    assert_eq!(
        (&part["account_id"], &part["times"]),
        (&json!(people[0].id), &json!(1))
    );

    let found = read(&site, &module, lea, "").await;
    assert_eq!(
        (&found["mine"], &found["may_answer"], &found["times"]),
        (&json!([]), &json!(false), &json!(1))
    );
    let again = respond(&site, &module, lea, stayed()).await;
    assert_eq!(refused(&again), (409, "activity_survey.answered"));
    let named = site
        .change(&module, json!({ "settings": { "anonymous": false } }))
        .await;
    assert_eq!(refused(&named), (409, "activity_survey.anonymity_fixed"));
    site.drop().await;
}

#[tokio::test]
async fn several_responses_of_a_person_are_all_kept_where_they_may_give_them() {
    let site = site().await;
    let course = site.course("A3").await;
    let people = learners(&site, &course, &["lea"]).await;
    let module = survey(&site, &course, json!({ "anonymous": false, "several": true })).await;
    let lea = &people[0].session;
    respond(&site, &module, lea, stayed()).await.ok();
    let found = respond(&site, &module, lea, stayed()).await.ok().body;
    assert_eq!(
        (&found["times"], &found["mine"]),
        (&json!(2), &json!([])),
        "each starts empty"
    );
    assert_eq!(rows(&site, "response").await.len(), 2);
    site.drop().await;
}

#[tokio::test]
async fn it_is_answered_between_its_dates_by_those_who_learn() {
    let site = site().await;
    let course = site.course("A4").await;
    let people = learners(&site, &course, &["lea"]).await;
    let otto = site.person("otto").await;
    let module = survey(&site, &course, json!({})).await;
    let lea = &people[0].session;
    let settings = |key: &str, at: &str| json!({ "settings": { key: at } });

    site.change(&module, settings("opens_at", "2999-01-01T00:00:00Z"))
        .await
        .ok();
    let found = read(&site, &module, lea, "").await;
    assert_eq!(
        (&found["window"], &found["questions"]),
        (&json!("early"), &json!([]))
    );
    assert_eq!(
        refused(&respond(&site, &module, lea, stayed()).await),
        (409, "activity_survey.not_open")
    );
    site.change(&module, settings("opens_at", "2020-01-01T00:00:00Z"))
        .await
        .ok();
    site.change(&module, settings("closes_at", "2020-02-01T00:00:00Z"))
        .await
        .ok();
    assert_eq!(
        refused(&respond(&site, &module, lea, stayed()).await),
        (409, "activity_survey.closed")
    );
    site.change(&module, settings("closes_at", "2090-02-01T00:00:00Z"))
        .await
        .ok();
    let teacher = respond(&site, &module, &site.admin, stayed()).await;
    assert_eq!(refused(&teacher), (403, "access.denied"));
    let stranger = respond(&site, &module, &otto.session, stayed()).await;
    assert_eq!(stranger.status.as_u16(), 404);
    respond(&site, &module, lea, stayed()).await.ok();
    site.drop().await;
}
