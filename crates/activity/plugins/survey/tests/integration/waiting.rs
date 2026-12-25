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

//! What waits in an anonymous survey, tried as somebody would who reads everything before and after each response and
//! knows, from the progress of the course, who has just sent it.

use axum::http::Method;
use http_body_util::BodyExt;
use kampus_activities::{Activities, ModuleId};
use kampus_courses::Place;
use kampus_module::Identities;
use serde_json::{Value, json};

use super::support::site::{Course, Person, Site, site};
use super::world::{CAME, CHANGE, ask, came, learners, questions, read, refused, respond, stayed, survey};

/// How many responses a survey tells that wait.
async fn waiting(site: &Site, module: &str) -> i64 {
    read(site, module, &site.admin, "/results").await["waiting"]
        .as_i64()
        .unwrap()
}

/// How many responses a survey tells the answers of.
async fn told(site: &Site, module: &str) -> i64 {
    read(site, module, &site.admin, "/results").await["responses"]
        .as_i64()
        .unwrap()
}

/// All that a teacher can read of a survey, but how many have answered and the identifier of each request.
async fn seen(site: &Site, module: &str) -> Vec<Value> {
    let mut seen = Vec::new();
    for what in [
        "",
        "/results",
        "/responses",
        &format!("/questions/{CHANGE}/texts"),
        "/people",
    ] {
        let path = format!("/activity_survey/surveys/{module}{what}");
        let mut answer = site.get(&site.admin, &path).await;
        if let Some(body) = answer.body.as_object_mut() {
            for told in ["waiting", "answered", "request_id"] {
                body.remove(told);
            }
        }
        seen.push(json!([what, answer.status.as_u16(), answer.body]));
    }
    let file = site
        .raw(&site.admin, &format!("/activity_survey/surveys/{module}/export"))
        .await;
    let status = file.status().as_u16();
    let file = file.into_body().collect().await.unwrap().to_bytes();
    let file = String::from_utf8(file.to_vec()).unwrap();
    seen.push(json!([status, file.split("\"request_id\"").next()]));
    seen
}

/// What is said to whoever tries to take away each question and each option.
async fn tried(site: &Site, module: &str) -> Vec<(u16, String)> {
    let mut tried = Vec::new();
    let all = questions();
    let version = read(site, module, &site.admin, "").await["version"]
        .as_i64()
        .unwrap();
    for at in 0..all.len() {
        let mut without = all.clone();
        without.remove(at);
        if at == 0 {
            without[0]["depends"] = json!(null);
        }
        let mut attempts = vec![without];
        for option in 0..all[at]["options"].as_array().map_or(0, Vec::len) {
            let mut fewer = all.clone();
            let options = fewer[at]["options"].as_array_mut().unwrap();
            options[option]["id"] = json!(uuid_like(at, option));
            if at == 0 {
                fewer[1]["depends"] = json!(null);
            }
            attempts.push(fewer);
        }
        for attempt in attempts {
            let answer = ask(site, module, &site.admin, version, &attempt).await;
            tried.push((answer.status.as_u16(), answer.code().to_owned()));
        }
    }
    tried
}

/// An option there was not.
fn uuid_like(question: usize, option: usize) -> String {
    format!("018f0000-0000-7000-8000-0000000009{question}{option}")
}

/// An anonymous survey, with some people who learn in its course.
async fn open(site: &Site, code: &str, names: &[&str], settings: Value) -> (Course, Vec<Person>, String) {
    let course = site.course(code).await;
    let people = learners(site, &course, names).await;
    let module = survey(site, &course, settings).await;
    (course, people, module)
}

/// Closes a survey, or opens it again.
async fn closes(site: &Site, module: &str, at: &str) {
    site.change(module, json!({ "settings": { "closes_at": at } }))
        .await
        .ok();
}

/// A moment that went by, and one far away.
const PAST: &str = "2020-01-01T00:00:00Z";
const FAR: &str = "2090-01-01T00:00:00Z";

#[tokio::test]
async fn whoever_reads_everything_after_each_response_learns_only_how_many_there_are() {
    let site = site().await;
    let names = ["ana", "bea", "cris", "dan", "eva", "fer"];
    let (_, people, module) = open(&site, "W1", &names, json!({ "results": true })).await;
    let answers = |at: usize| {
        came(
            &[1 + at % 2],
            1 + at % 3,
            &at.to_string(),
            &format!("Written by {at}"),
        )
    };
    let mut before = seen(&site, &module).await;
    for ((at, person), sent) in people.iter().enumerate().zip(1_i64..) {
        respond(&site, &module, &person.session, answers(at)).await.ok();
        let after = seen(&site, &module).await;
        let part = read(&site, &module, &site.admin, "/participation").await;
        assert_eq!(part["answered"], json!(sent), "who took part is told");
        assert_eq!(waiting(&site, &module).await, sent % 3);
        if sent % 3 == 0 {
            assert_ne!(after, before, "three come in together");
            assert_eq!(told(&site, &module).await, sent);
        } else {
            assert_eq!(after, before, "nothing tells the response of one more");
            let tried = tried(&site, &module).await;
            assert!(
                tried
                    .iter()
                    .all(|said| *said == (409, "activity_survey.responses_waiting".to_owned())),
                "nor does what may not be taken away: {tried:?}"
            );
        }
        before = after;
    }
    let mine = read(&site, &module, &people[0].session, "/results").await;
    assert_eq!((&mine["responses"], &mine["waiting"]), (&json!(6), &json!(0)));
    site.drop().await;
}

#[tokio::test]
async fn of_those_who_send_at_once_the_last_one_lets_all_in() {
    for round in 0..3 {
        let site = site().await;
        let (_, people, module) = open(&site, "W2", &["ana", "bea", "cris", "dan"], json!({})).await;
        respond(&site, &module, &people[0].session, stayed()).await.ok();
        let (one, other) = tokio::join!(
            respond(&site, &module, &people[1].session, stayed()),
            respond(&site, &module, &people[2].session, stayed()),
        );
        one.ok();
        other.ok();
        assert_eq!(
            (told(&site, &module).await, waiting(&site, &module).await),
            (3, 0),
            "round {round}"
        );
        respond(&site, &module, &people[3].session, stayed()).await.ok();
        assert_eq!(
            (told(&site, &module).await, waiting(&site, &module).await),
            (3, 1)
        );
        site.drop().await;
    }
}

#[tokio::test]
async fn several_of_one_person_are_not_those_of_several() {
    let site = site().await;
    let (_, people, module) = open(&site, "W3", &["ana", "bea", "cris"], json!({ "several": true })).await;
    for _ in 0..4 {
        respond(&site, &module, &people[0].session, stayed()).await.ok();
    }
    respond(&site, &module, &people[1].session, stayed()).await.ok();
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (0, 5)
    );
    respond(&site, &module, &people[2].session, stayed()).await.ok();
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (6, 0)
    );
    respond(&site, &module, &people[0].session, stayed()).await.ok();
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (6, 1)
    );
    site.drop().await;
}

#[tokio::test]
async fn once_it_closes_those_that_wait_come_in_and_stay_when_it_opens_again() {
    let site = site().await;
    let names = ["ana", "bea", "cris", "dan", "eva"];
    let (_, people, module) = open(&site, "W4", &names, json!({})).await;
    for person in &people[..4] {
        respond(&site, &module, &person.session, stayed()).await.ok();
    }
    closes(&site, &module, FAR).await;
    let path = format!(
        "/activities/course-modules/{module}/exceptions/accounts/{}",
        people[4].id
    );
    let exception = site
        .put(&site.admin, &path, json!({ "closes_at": FAR }))
        .await
        .ok()
        .id();
    closes(&site, &module, PAST).await;
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (3, 1),
        "somebody may still answer it"
    );
    respond(&site, &module, &people[4].session, stayed()).await.ok();
    assert_eq!(waiting(&site, &module).await, 2);
    site.call(
        Method::DELETE,
        &format!("/activities/exceptions/{exception}"),
        Some(&site.admin),
        None,
    )
    .await
    .ok();
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (5, 0)
    );
    closes(&site, &module, FAR).await;
    assert_eq!(
        (told(&site, &module).await, waiting(&site, &module).await),
        (5, 0)
    );
    site.drop().await;
}

#[tokio::test]
async fn with_too_few_in_all_nothing_is_told_even_once_it_closes() {
    let site = site().await;
    let (_, people, module) = open(&site, "W5", &["ana", "bea"], json!({})).await;
    for person in &people {
        respond(&site, &module, &person.session, stayed()).await.ok();
    }
    closes(&site, &module, PAST).await;
    let results = read(&site, &module, &site.admin, "/results").await;
    assert_eq!(
        (&results["shown"], &results["responses"], &results["waiting"]),
        (&json!("too_few"), &json!(0), &json!(2))
    );
    site.drop().await;
}

#[tokio::test]
async fn deleting_a_response_sends_none_back_to_wait_and_one_that_waits_is_not_found() {
    let site = site().await;
    let (_, people, module) = open(&site, "W6", &["ana", "bea", "cris", "dan"], json!({})).await;
    for person in &people {
        respond(&site, &module, &person.session, stayed()).await.ok();
    }
    let page = read(&site, &module, &site.admin, "/responses").await;
    assert_eq!((&page["total"], &page["waiting"]), (&json!(3), &json!(1)));
    let gone = page["items"][0]["id"].as_str().unwrap();
    let delete = async |response: &str| {
        let path = format!("/activity_survey/surveys/{module}/responses/{response}");
        site.call(Method::DELETE, &path, Some(&site.admin), None).await
    };
    delete(gone).await.ok();
    let page = read(&site, &module, &site.admin, "/responses").await;
    assert_eq!((&page["total"], &page["waiting"]), (&json!(2), &json!(1)));
    let schema = site.db.prefix().schema("activity_survey");
    let waits: uuid::Uuid = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select id from {schema}.response where waiting"
    )))
    .fetch_one(site.db.pool())
    .await
    .unwrap();
    let hidden = delete(&waits.to_string()).await;
    assert_eq!(refused(&hidden), (404, "activity_survey.response_not_found"));
    assert_eq!(waiting(&site, &module).await, 1);
    site.drop().await;
}

#[tokio::test]
async fn what_waits_goes_on_waiting_in_another_course() {
    let site = site().await;
    let (_, people, module) = open(&site, "W7", &["ana", "bea", "cris"], json!({})).await;
    for person in &people[..2] {
        respond(&site, &module, &person.session, stayed()).await.ok();
    }
    let away = site.course("W8").await;
    site.enrol(&away, "learner", &people.iter().collect::<Vec<_>>())
        .await;
    let activities = site.context.service::<Activities>().unwrap();
    let (admin, id): (_, ModuleId) = (&site.administrator, module.parse().unwrap());
    let exported = activities.export_module(admin, id, &site.context).await.unwrap();
    let mut identities = Identities::default();
    for person in &people {
        identities.insert(Identities::ACCOUNT, person.id, person.id);
    }
    let at = (away.section.parse().unwrap(), Place::Last);
    let brought = activities
        .import_module(admin, at, &exported, &mut identities, &site.context)
        .await
        .unwrap();
    let mut after = None;
    loop {
        let part = activities
            .export_people(admin, id, after.as_ref(), &site.context)
            .await
            .unwrap();
        activities
            .import_people(admin, brought.id, &part, &mut identities, &site.context)
            .await
            .unwrap();
        after = part.next;
        if after.is_none() {
            break;
        }
    }
    let there = brought.id.to_string();
    assert_eq!((told(&site, &there).await, waiting(&site, &there).await), (0, 2));
    let asked = read(&site, &there, &people[2].session, "").await;
    let (came, no) = (
        &asked["questions"][0]["id"],
        &asked["questions"][0]["options"][1]["id"],
    );
    let answers = json!([{ "question": came, "options": [no] }]);
    respond(&site, &there, &people[2].session, answers).await.ok();
    assert_eq!((told(&site, &there).await, waiting(&site, &there).await), (3, 0));
    assert_ne!(came, &json!(CAME), "its questions are its own");
    site.drop().await;
}
