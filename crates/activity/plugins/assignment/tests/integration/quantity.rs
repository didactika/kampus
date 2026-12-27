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
//! Work in quantity: the order and what came late in the list, several people graded at once, the sheet of grades out and
//! back in, and the work of everybody in one file.

use std::io::{Cursor, Read};

use axum::http::{StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use zip::ZipArchive;

use super::support::site::{Course, Person, Site, site};
use super::world::{WORK, assignment, at, give_back, grade, hand_in, learners, refused, save, send, work_of};

/// A moment that passed.
const PAST: &str = "2024-01-10T10:00:00Z";

/// The people of an assignment, by name, as the list tells them.
async fn listed(site: &Site, module: &str, query: &str) -> Vec<Value> {
    let path = at(module, &format!("/submissions{query}"));
    let page = site.get(&site.admin, &path).await.ok();
    page.body["items"].as_array().unwrap().clone()
}

/// The names of some people.
fn names(people: &[Value]) -> Vec<&str> {
    people.iter().map(|one| one["name"].as_str().unwrap()).collect()
}

/// The grade of somebody of the list, to be sent.
fn given(person: &Value, value: &Value) -> Value {
    json!({
        "key": person["key"], "work_version": person["work_version"], "version": person["grade_version"], "value": value,
    })
}

/// Grades several people; answers what became of each.
async fn several(site: &Site, module: &str, session: &str, grades: Vec<Value>) -> Vec<Value> {
    let path = at(module, "/submissions/grades");
    let answer = site.post(session, &path, json!({ "grades": grades })).await.ok();
    answer.body.as_array().unwrap().clone()
}

/// Why each was refused.
fn refusals(kept: &[Value]) -> Vec<Option<&str>> {
    kept.iter().map(|one| one["refused"].as_str()).collect()
}

/// Three people who handed in one after another, the last by name first, and one who did not.
async fn three(site: &Site, name: &str, more: Value) -> (Course, Vec<Person>, String) {
    let course = site.course(name).await;
    let people = learners(site, &course, &["ana", "bea", "cris", "dana"]).await;
    let module = assignment(site, &course, more).await;
    for person in people[..3].iter().rev() {
        hand_in(site, &module, &person.session, "<p>One two</p>")
            .await
            .ok();
    }
    (course, people, module)
}

#[tokio::test]
async fn the_list_goes_by_when_they_handed_in_and_finds_what_came_late() {
    let site = site().await;
    let (_, people, module) = three(&site, "Q1", json!({ "due_at": PAST })).await;
    assert_eq!(
        names(&listed(&site, &module, "?order=handed_in").await),
        ["cris", "bea", "ana", "dana"]
    );
    let first = site
        .get(&site.admin, &at(&module, "/submissions?order=handed_in&limit=2"))
        .await
        .ok()
        .body;
    let next = format!(
        "?order=handed_in&limit=2&after={}",
        first["next"].as_str().unwrap()
    );
    assert_eq!(names(&listed(&site, &module, &next).await), ["ana", "dana"]);
    let path = format!("/submissions/{}/around?order=handed_in", people[1].id);
    let around = site.get(&site.admin, &at(&module, &path)).await.ok().body;
    assert_eq!(
        (
            &around["previous"]["name"],
            &around["next"]["name"],
            &around["place"]
        ),
        (&json!("cris"), &json!("ana"), &json!(2))
    );

    let more = json!({ "due_at": "2126-01-01T00:00:00Z", "reason": "More time" });
    let path = format!(
        "/activities/course-modules/{module}/exceptions/accounts/{}",
        people[1].id
    );
    site.put_version(&site.admin, &path, &json!(0), more).await.ok();
    assert_eq!(
        names(&listed(&site, &module, "?standing=late").await),
        ["ana", "cris"],
        "one with more time is not late"
    );
    site.drop().await;
}

#[tokio::test]
async fn several_are_graded_at_once_and_one_that_cannot_be_stops_no_other() {
    let site = site().await;
    let (course, people, module) = three(&site, "Q2", json!({ "max_grade": 10 })).await;
    let tess = site.person("tess").await;
    site.enrol(&course, "teacher", &[&tess]).await;
    let said = json!({ "value": "4", "feedback": "<p>Tell me more</p>" });
    grade(&site, &module, &tess.session, (&people[1], 0), said)
        .await
        .ok();
    let list = listed(&site, &module, "").await;
    let grades = vec![
        given(&list[0], &json!("7.5")),
        given(&list[1], &json!(6)),
        given(&list[2], &json!("11")),
        given(&list[3], &json!("2")),
        json!({ "key": tess.id, "work_version": 0, "version": 0, "value": "10" }),
        json!({ "key": course.id, "work_version": 0, "version": 0, "value": "1" }),
    ];
    let kept = several(&site, &module, &tess.session, grades.clone()).await;
    assert_eq!(
        refusals(&kept),
        [
            None,
            None,
            Some("out_of_range"),
            None,
            Some("own_work"),
            Some("unknown")
        ]
    );
    let bea = work_of(&site, &module, &tess.session, &people[1]).await.ok().body;
    assert_eq!(
        (
            &bea["mark"]["value"],
            &bea["mark"]["feedback"],
            &bea["mark"]["version"]
        ),
        (&json!("6"), &json!("<p>Tell me more</p>"), &kept[1]["version"]),
        "what was said stays"
    );
    let path = format!("/records/courses/{}/grades/{}", course.id, people[0].id);
    let record = site.get(&site.admin, &path).await.ok().body.to_string();
    assert!(record.contains("7.5"), "{record}");

    let again = several(&site, &module, &tess.session, grades[..2].to_vec()).await;
    assert_eq!(again, kept[..2], "the same ones may be sent again");
    let bea = work_of(&site, &module, &tess.session, &people[1]).await.ok().body;
    assert_eq!(
        bea["history"].as_array().unwrap().len(),
        3,
        "and nothing is written twice"
    );
    let late = several(&site, &module, &tess.session, vec![given(&list[0], &json!("1"))]).await;
    assert_eq!(refusals(&late), [Some("changed")]);

    let list = listed(&site, &module, "").await;
    let gone = several(&site, &module, &tess.session, vec![given(&list[1], &json!(null))]).await;
    assert_eq!(refusals(&gone), [None]);
    let bea = work_of(&site, &module, &tess.session, &people[1]).await.ok().body;
    assert_eq!(
        (&bea["mark"]["value"], &bea["mark"]["feedback"]),
        (&json!(null), &json!("<p>Tell me more</p>"))
    );

    let path = at(&module, "/submissions/grades");
    let many = vec![given(&list[0], &json!("1")); 101];
    let answer = site.post(&tess.session, &path, json!({ "grades": many })).await;
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "too_many");
    let answer = site
        .post(&people[0].session, &path, json!({ "grades": [] }))
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn work_that_changed_since_the_list_was_read_is_not_graded_from_it() {
    let site = site().await;
    let (_, people, module) = three(&site, "Q3", json!({ "drafts": true })).await;
    let list = listed(&site, &module, "").await;
    give_back(&site, &module, &site.admin, &people[0], "").await.ok();
    hand_in(&site, &module, &people[0].session, "<p>Better</p>")
        .await
        .ok();
    let kept = several(&site, &module, &site.admin, vec![given(&list[0], &json!("50"))]).await;
    assert_eq!(refusals(&kept), [Some("changed")]);

    save(
        &site,
        &module,
        &people[3].session,
        0,
        json!({ "text": "<p>Mine</p>" }),
    )
    .await
    .ok();
    let list = listed(&site, &module, "").await;
    assert_eq!(list[3]["work_version"], 0, "a draft is not there for them");
    let kept = several(&site, &module, &site.admin, vec![given(&list[3], &json!("50"))]).await;
    assert_eq!(refusals(&kept), [None]);
    site.drop().await;
}

#[tokio::test]
async fn a_sheet_goes_out_with_the_grades_and_tells_what_it_would_change_when_it_is_back() {
    let site = site().await;
    let (_, people, module) = three(&site, "Q4", json!({ "max_grade": 10 })).await;
    grade(
        &site,
        &module,
        &site.admin,
        (&people[1], 0),
        json!({ "value": "4.5" }),
    )
    .await
    .ok();
    let path = at(&module, "/submissions/sheet");
    let answer = site
        .raw(&site.admin, &format!("{path}?standing=handed_in&decimals=comma"))
        .await;
    assert_eq!(answer.headers()[header::CONTENT_TYPE], "text/csv; charset=utf-8");
    let sent = answer.into_body().collect().await.unwrap().to_bytes();
    let sheet = String::from_utf8(sent.to_vec()).unwrap();
    let lines: Vec<&str> = sheet.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(lines[0], "id;name;state;handed_in_at;late;grade;max_grade");
    assert_eq!(lines.len(), 4, "{sheet}");
    assert!(
        lines[2].starts_with(&format!("{};bea;submitted;2", people[1].id))
            && lines[2].ends_with(";\"4,5\";10"),
        "{sheet}"
    );

    let sheet = format!(
        "\u{feff}Name;ID;Grade\r\n\"Ana; the first\";{};7,25\r\nbea;{};4,50\r\ncris;{};\r\ndana;{};eleven\r\ndana;{};3\r\n\
         nobody;1;3\r\n",
        people[0].id, people[1].id, people[2].id, people[3].id, people[3].id
    );
    let preview = site
        .post(&site.admin, &path, json!({ "sheet": sheet }))
        .await
        .ok()
        .body;
    let changes = preview["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1, "{preview}");
    assert_eq!(
        (&changes[0]["name"], &changes[0]["before"], &changes[0]["after"]),
        (&json!("ana"), &json!(null), &json!("7.25"))
    );
    assert_eq!(preview["same"], 2);
    let problems: Vec<_> = preview["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["line"].as_i64().unwrap(),
                p["what"].as_str().unwrap(),
                p["name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        problems,
        [
            (5, "no_number", "dana"),
            (6, "repeated", "dana"),
            (7, "unknown", "nobody")
        ]
    );
    let list = listed(&site, &module, "").await;
    assert_eq!(
        list[0]["grade"],
        json!(null),
        "nothing changes until the grades are given"
    );
    let change = &changes[0];
    let grades = vec![json!({
        "key": change["key"], "work_version": change["work_version"], "version": change["version"], "value": change["after"],
    })];
    assert_eq!(
        refusals(&several(&site, &module, &site.admin, grades).await),
        [None]
    );

    let none = site
        .post(&site.admin, &path, json!({ "sheet": "one,two\n1,2\n" }))
        .await;
    refused(&none, StatusCode::UNPROCESSABLE_ENTITY, "sheet_invalid");
    for answer in [
        site.get(&people[0].session, &path).await,
        site.post(&people[0].session, &path, json!({ "sheet": "" })).await,
    ] {
        assert_eq!(answer.status, StatusCode::FORBIDDEN);
    }
    site.drop().await;
}

#[tokio::test]
async fn the_work_of_everybody_is_taken_in_one_file_with_a_folder_for_each() {
    let site = site().await;
    let course = site.course("Q5").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let path = at(&module, "/submissions/archive");
    refused(
        &site.get(&site.admin, &path).await,
        StatusCode::CONFLICT,
        "nothing_to_download",
    );
    let files = [
        send(&site, &module, &people[0].session, WORK, "summer.txt").await,
        send(&site, &module, &people[0].session, WORK, "Summer.txt").await,
    ];
    let work = json!({ "text": "<p>The sea</p>", "files": files, "hand_in": true });
    save(&site, &module, &people[0].session, 0, work).await.ok();
    hand_in(&site, &module, &people[1].session, "<p>One</p>")
        .await
        .ok();
    save(
        &site,
        &module,
        &people[2].session,
        0,
        json!({ "text": "<p>Mine</p>" }),
    )
    .await
    .ok();
    let taken = async |query: &str| {
        let answer = site.raw(&site.admin, &format!("{path}{query}")).await;
        assert_eq!(answer.headers()[header::CONTENT_TYPE], "application/zip");
        let data = answer.into_body().collect().await.unwrap().to_bytes();
        let mut zip = ZipArchive::new(Cursor::new(data)).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
        names.sort();
        let mut text = String::new();
        zip.by_name("ana/text.html")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert!(text.contains("<p>The sea</p>"), "{text}");
        names
    };
    assert_eq!(
        taken("").await,
        [
            "ana/Summer (2).txt",
            "ana/summer.txt",
            "ana/text.html",
            "bea/text.html"
        ],
        "a draft is only its author's"
    );
    assert_eq!(taken("?search=ana").await.len(), 3);
    assert_eq!(
        site.get(&people[0].session, &path).await.status,
        StatusCode::FORBIDDEN
    );
    site.drop().await;
}
