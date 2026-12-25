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

//! The questions: what makes sense together, who changes them, and what stays once somebody answered.

use serde_json::json;

use super::support::site::site;
use super::world::{
    CAME, CHANGE, HOURS, LIKED, ask, learners, option, problems, questions, read, refused, respond, stayed,
    survey,
};

#[tokio::test]
async fn questions_that_make_no_sense_are_refused_each_with_its_problem() {
    let site = site().await;
    let course = site.course("Q1").await;
    let module = survey(&site, &course, json!({})).await;
    let wrong = [
        json!({ "id": CAME, "kind": "choice", "text": " ", "options": [{ "id": option(CAME, 1), "text": "Yes" }] }),
        json!({ "id": LIKED, "kind": "rating", "text": "How?", "options": [
            { "id": option(LIKED, 1), "text": "Poor" }, { "id": option(LIKED, 2), "text": "Good", "value": "2" } ] }),
        json!({ "id": HOURS, "kind": "number", "text": "Hours?", "min": "5", "max": "1" }),
        json!({ "id": CHANGE, "kind": "text", "text": "And?",
                "depends": { "question": HOURS, "option": option(HOURS, 1) } }),
    ];
    let answer = ask(&site, &module, &site.admin, 2, &wrong).await;
    assert_eq!(refused(&answer), (422, "activity_survey.questions_invalid"));
    let expected = [
        (CAME, "options", "min"),
        (CAME, "text", "required"),
        (LIKED, "options", "value"),
        (HOURS, "max", "range"),
        (CHANGE, "depends", "one_of"),
    ];
    let expected: Vec<_> = expected
        .iter()
        .map(|(question, field, rule)| (format!("{question}.{field}"), (*rule).to_owned()))
        .collect();
    assert_eq!(problems(&answer), expected);
    site.drop().await;
}

#[tokio::test]
async fn two_who_change_them_at_once_do_not_undo_each_other() {
    let site = site().await;
    let course = site.course("Q2").await;
    let people = learners(&site, &course, &["lea"]).await;
    let module = survey(&site, &course, json!({})).await;
    let mut asked = questions();
    asked.truncate(1);
    ask(&site, &module, &site.admin, 2, &asked).await.ok();
    let late = ask(&site, &module, &site.admin, 2, &questions()).await;
    assert_eq!(refused(&late), (412, "activity_survey.questions_changed"));
    let learner = ask(&site, &module, &people[0].session, 3, &asked).await;
    assert_eq!(refused(&learner), (403, "access.denied"));
    let taken = site
        .get(
            &people[0].session,
            &format!("/activity_survey/surveys/{module}/questions"),
        )
        .await;
    assert_eq!(refused(&taken), (403, "access.denied"));
    let found = read(&site, &module, &site.admin, "").await;
    assert_eq!(found["questions"].as_array().unwrap().len(), 1);
    site.drop().await;
}

#[tokio::test]
async fn what_somebody_answered_to_stays_and_the_rest_may_change() {
    let site = site().await;
    let course = site.course("Q3").await;
    let people = learners(&site, &course, &["lea"]).await;
    let module = survey(&site, &course, json!({ "anonymous": false })).await;
    respond(&site, &module, &people[0].session, stayed()).await.ok();

    let without = &questions()[2..];
    let gone = ask(&site, &module, &site.admin, 2, without).await;
    assert_eq!(refused(&gone), (409, "activity_survey.question_answered"));
    assert_eq!(gone.body["params"]["question"], "Did you come?");
    let mut fewer = questions();
    fewer[0]["options"][1] = json!({ "id": option(CAME, 3), "text": "Perhaps" });
    let fewer = ask(&site, &module, &site.admin, 2, &fewer).await;
    assert_eq!(refused(&fewer), (409, "activity_survey.question_answered"));

    let mut reworded = questions();
    reworded[0]["text"] = json!("Were you there?");
    reworded.truncate(2);
    reworded.swap_remove(1);
    let found = ask(&site, &module, &site.admin, 2, &reworded).await.ok().body;
    assert_eq!((&found["version"], &found["answered"]), (&json!(3), &json!(true)));
    assert_eq!(found["questions"][0]["text"], "Were you there?");
    site.drop().await;
}

#[tokio::test]
async fn the_questions_of_another_survey_are_not_taken_from_it() {
    let site = site().await;
    let course = site.course("Q4").await;
    let first = survey(&site, &course, json!({})).await;
    let second = site
        .add(&course, super::world::TYPE, "Another", json!({}))
        .await
        .ok()
        .id();
    let taken = ask(&site, &second, &site.admin, 1, &questions()).await;
    assert_eq!(refused(&taken), (409, "activity_survey.question_elsewhere"));
    let found = read(&site, &first, &site.admin, "").await;
    assert_eq!(found["questions"].as_array().unwrap().len(), 5);
    site.drop().await;
}
