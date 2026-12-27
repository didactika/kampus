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

//! What the answers add up to, for whoever reads them all and for learners; each response, and the file of them.

use http_body_util::BodyExt;
use kampus_activity::TakingPartAsk;
use serde_json::{Value, json};

use super::support::site::{Person, Site, site};
use super::world::{
    CAME, CHANGE, HOURS, LIKED, RATED, TYPE, came, learners, option, read, refused, respond, stayed, survey,
};

/// Three people answer: two came and one did not.
async fn answered(site: &Site, module: &str, people: &[Person]) {
    let answers = [
        came(&[1, 2], 3, "2", "The door"),
        came(&[1], 2, "5", "=1+1"),
        stayed(),
    ];
    for (person, answers) in people.iter().zip(answers) {
        respond(site, module, &person.session, answers).await.ok();
    }
}

/// What the results tell of a question.
fn of<'r>(results: &'r Value, question: &str) -> &'r Value {
    let questions = results["questions"].as_array().unwrap();
    questions.iter().find(|q| q["question"] == question).unwrap()
}

/// How the numbers of a question spread.
fn spread(found: &Value) -> Vec<(&str, &str, i64)> {
    let ranges = found["ranges"].as_array().unwrap().iter();
    ranges
        .map(|range| {
            let of = |end: &str| range[end].as_str().unwrap();
            (of("from"), of("to"), range["answers"].as_i64().unwrap())
        })
        .collect()
}

#[tokio::test]
async fn many_numbers_are_counted_by_ranges_of_a_round_size() {
    let site = site().await;
    let course = site.course("R9").await;
    let people = learners(&site, &course, &["ana"]).await;
    let settings = json!({ "anonymous": false, "several": true });
    let module = survey(&site, &course, settings).await;
    for hours in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 20, 20] {
        let answers = json!([
            { "question": CAME, "options": [option(CAME, 2)] },
            { "question": HOURS, "number": hours.to_string() },
        ]);
        respond(&site, &module, &people[0].session, answers).await.ok();
    }
    let results = read(&site, &module, &site.admin, "/results").await;
    let by_two = ["0", "2", "4", "6", "8", "10", "12", "14", "16", "18", "20"];
    let answers = [2, 2, 2, 2, 2, 2, 0, 0, 0, 2];
    let expected: Vec<_> = by_two
        .windows(2)
        .zip(answers)
        .map(|(ends, answers)| (ends[0], ends[1], answers))
        .collect();
    assert_eq!(
        spread(of(&results, HOURS)),
        expected,
        "the last range takes the most"
    );
    site.drop().await;
}

#[tokio::test]
async fn the_answers_of_a_survey_with_names_add_up_and_are_read_one_by_one() {
    let site = site().await;
    let course = site.course("R1").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = survey(&site, &course, json!({ "anonymous": false })).await;
    answered(&site, &module, &people).await;

    let results = read(&site, &module, &site.admin, "/results").await;
    assert_eq!(
        (&results["shown"], &results["responses"]),
        (&json!("shown"), &json!(3))
    );
    let liked = of(&results, LIKED);
    assert_eq!(liked["answers"], 2, "a person who chose two answered once");
    assert_eq!(
        (&liked["options"][0]["answers"], &liked["options"][1]["answers"]),
        (&json!(2), &json!(1))
    );
    let rated = of(&results, RATED);
    assert_eq!((&rated["mean"], &rated["median"]), (&json!("2.5"), &json!("2.5")));
    let hours = of(&results, HOURS);
    assert_eq!((&hours["mean"], &hours["median"]), (&json!("3.5"), &json!("3.5")));
    assert_eq!((&hours["least"], &hours["most"]), (&json!("2"), &json!("5")));
    assert_eq!(
        spread(hours),
        [("2", "2", 1), ("5", "5", 1)],
        "few numbers are counted one by one"
    );

    let texts = read(
        &site,
        &module,
        &site.admin,
        &format!("/questions/{CHANGE}/texts?limit=1"),
    )
    .await;
    assert_eq!(
        (&texts["total"], texts["items"].as_array().unwrap().len()),
        (&json!(2), 1)
    );
    let next = format!(
        "/questions/{CHANGE}/texts?limit=1&after={}",
        texts["next"].as_str().unwrap()
    );
    let rest = read(&site, &module, &site.admin, &next).await;
    assert_ne!(rest["items"][0]["text"], texts["items"][0]["text"]);
    assert!(rest["next"].is_null());

    let page = read(&site, &module, &site.admin, "/responses?limit=2").await;
    assert_eq!(
        (&page["total"], &page["items"][0]["name"]),
        (&json!(3), &json!("ana"))
    );
    assert_eq!(
        page["items"][0]["answers"][1]["options"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let next = format!("/responses?limit=2&after={}", page["next"].as_str().unwrap());
    let last = read(&site, &module, &site.admin, &next).await;
    assert_eq!(
        (&last["items"][0]["name"], &last["items"][0]["number"]),
        (&json!("cris"), &json!(3))
    );
    let own = format!("/responses?account={}", people[1].id);
    let own = read(&site, &module, &site.admin, &own).await;
    assert_eq!(
        (&own["total"], &own["items"][0]["name"]),
        (&json!(1), &json!("bea"))
    );

    let there = read(&site, &module, &site.admin, "/people?answered=true").await;
    assert_eq!(
        (&there["total"], &there["items"][0]["times"]),
        (&json!(3), &json!(1))
    );
    let refused_to = site
        .get(
            &people[0].session,
            &format!("/activity_survey/surveys/{module}/responses"),
        )
        .await;
    assert_eq!(refused(&refused_to), (403, "access.denied"));
    site.drop().await;
}

#[tokio::test]
async fn an_anonymous_survey_shows_nothing_until_enough_people_answer() {
    let site = site().await;
    let course = site.course("R2").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let group = site.group(&course, "Red", &[&people[0]]).await;
    let module = survey(&site, &course, json!({ "results": true })).await;
    let at = |what: &str| format!("/activity_survey/surveys/{module}{what}");
    let seen = read(&site, &module, &people[0].session, "/results").await;
    assert_eq!(seen["shown"], "after_answering");
    for person in &people[..2] {
        respond(&site, &module, &person.session, stayed()).await.ok();
    }
    let few = read(&site, &module, &site.admin, "/results").await;
    assert_eq!(
        (&few["shown"], &few["waiting"], &few["questions"]),
        (&json!("too_few"), &json!(2), &json!([]))
    );
    for what in ["/responses", "/export", &format!("/questions/{CHANGE}/texts")] {
        let answer = site.get(&site.admin, &at(what)).await;
        assert_eq!(refused(&answer), (409, "activity_survey.too_few"), "{what}");
    }
    respond(&site, &module, &people[2].session, came(&[1], 3, "4", "Nothing"))
        .await
        .ok();

    let seen = read(&site, &module, &people[0].session, "/results").await;
    assert_eq!((&seen["shown"], &seen["responses"]), (&json!("shown"), &json!(3)));
    let hours = of(&seen, HOURS);
    assert_eq!(
        (&hours["mean"], &hours["least"], &hours["ranges"]),
        (&json!("4"), &json!(null), &json!([]))
    );
    let page = read(&site, &module, &site.admin, "/responses").await;
    for response in page["items"].as_array().unwrap() {
        assert_eq!(
            (&response["account"], &response["submitted_at"]),
            (&json!(null), &json!(null))
        );
    }
    for what in [
        format!("/results?group={group}"),
        format!("/responses?account={}", people[0].id),
        "/people".to_owned(),
    ] {
        let answer = site.get(&site.admin, &at(&what)).await;
        assert_eq!(refused(&answer), (409, "activity_survey.anonymous"), "{what}");
    }
    let part = read(&site, &module, &site.admin, "/participation").await;
    assert_eq!(
        (&part["expected"], &part["answered"], &part["may_remind"]),
        (&json!(3), &json!(3), &json!(false))
    );
    site.drop().await;
}

#[tokio::test]
async fn in_separate_groups_each_counts_the_answers_of_their_own() {
    let site = site().await;
    let course = site.course("R3").await;
    let people = learners(&site, &course, &["ana", "bea", "cris", "dan"]).await;
    site.group(&course, "Red", &[&people[0], &people[1], &people[2]])
        .await;
    let blue = site.group(&course, "Blue", &[&people[3]]).await;
    site.work_apart(&course).await;
    let module = survey(&site, &course, json!({ "anonymous": false, "results": true })).await;
    answered(&site, &module, &people).await;
    respond(&site, &module, &people[3].session, stayed()).await.ok();
    let red = read(&site, &module, &people[0].session, "/results").await;
    assert_eq!((&red["shown"], &red["responses"]), (&json!("shown"), &json!(3)));
    let alone = read(&site, &module, &people[3].session, "/results").await;
    assert_eq!(alone["shown"], "too_few");
    let asked = read(&site, &module, &site.admin, &format!("/results?group={blue}")).await;
    assert_eq!(asked["responses"], 1);
    let other = site
        .get(
            &people[0].session,
            &format!("/activity_survey/surveys/{module}/results?group={blue}"),
        )
        .await;
    assert_eq!(refused(&other), (403, "access.denied"));
    site.drop().await;
}

#[tokio::test]
async fn a_response_that_is_taken_away_may_be_given_again_only_with_names() {
    for anonymous in [false, true] {
        let site = site().await;
        let course = site.course("R4").await;
        let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
        let module = survey(&site, &course, json!({ "anonymous": anonymous, "change": false })).await;
        answered(&site, &module, &people).await;
        let page = read(&site, &module, &site.admin, "/responses").await;
        let response = page["items"][0]["id"].as_str().unwrap();
        let path = format!("/activity_survey/surveys/{module}/responses/{response}");
        let learner = site
            .call(axum::http::Method::DELETE, &path, Some(&people[0].session), None)
            .await;
        assert_eq!(refused(&learner), (403, "access.denied"));
        site.call(axum::http::Method::DELETE, &path, Some(&site.admin), None)
            .await
            .ok();
        let gone = site
            .call(axum::http::Method::DELETE, &path, Some(&site.admin), None)
            .await;
        assert_eq!(refused(&gone), (404, "activity_survey.response_not_found"));
        let mut may = Vec::new();
        for person in &people {
            may.push(read(&site, &module, &person.session, "").await["may_answer"].clone());
        }
        assert_eq!(may, [json!(!anonymous), json!(false), json!(false)]);
        site.drop().await;
    }
}

#[tokio::test]
async fn the_file_has_a_line_for_each_response_and_nothing_a_spreadsheet_would_run() {
    let site = site().await;
    let course = site.course("R5").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = survey(&site, &course, json!({ "anonymous": false })).await;
    answered(&site, &module, &people).await;
    let answer = site
        .raw(&site.admin, &format!("/activity_survey/surveys/{module}/export"))
        .await;
    let file = answer.headers()["content-disposition"]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(
        file.contains("The visit.csv") || file.contains("The%20visit.csv"),
        "{file}"
    );
    let content = answer.into_body().collect().await.unwrap().to_bytes();
    let content = String::from_utf8(content.to_vec()).unwrap();
    let lines: Vec<&str> = content.lines().collect();
    assert_eq!(
        lines[0],
        "number,name,answered_at,Did you come?,What did you like?,How was it?,How many hours?,What would you change?"
    );
    assert!(
        lines[1].starts_with("1,ana,20")
            && lines[1].ends_with("Yes,\"The garden; The library\",Good,2,The door")
    );
    assert!(lines[2].ends_with(",The garden,Fair,5,'=1+1"), "{}", lines[2]);
    assert!(lines[3].ends_with(",No,,,,"), "{}", lines[3]);
    assert_eq!(lines.len(), 4);
    site.drop().await;
}

#[tokio::test]
async fn who_answered_is_told_of_a_survey_with_names_and_never_of_an_anonymous_one() {
    let site = site().await;
    let course = site.course("R9").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let declared = kampus_activity_survey::MODULE.activity_types[0]
        .taking_part
        .unwrap();
    let who = async |module: &str| {
        let ask = TakingPartAsk {
            module: module.parse().unwrap(),
            services: &site.context,
        };
        (declared.read)(ask).await.unwrap()
    };
    let named = survey(&site, &course, json!({ "anonymous": false })).await;
    respond(&site, &named, &people[0].session, stayed()).await.ok();
    let told = who(&named).await.unwrap();
    let told: Vec<String> = told.keys().map(ToString::to_string).collect();
    assert_eq!(told, [people[0].id.to_string()]);

    let promised = site
        .add(&course, TYPE, "Between us", json!({ "anonymous": true }))
        .await
        .ok()
        .id();
    assert!(who(&promised).await.is_none());
    site.drop().await;
}
