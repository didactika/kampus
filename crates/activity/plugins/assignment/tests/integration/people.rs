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

//! Where the work of everybody stands: the list, its pages and how many wait, and the list of the activities of a course.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::{Course, Person, Site, site};
use super::world::{assignment, at, give_back, grade, hand_in, learners, read, save};

/// The names of a page of people.
fn names(page: &Value) -> Vec<&str> {
    let items = page["items"].as_array().unwrap();
    items.iter().map(|one| one["name"].as_str().unwrap()).collect()
}

/// Five people of a course and an assignment with drafts, where two handed in and one of them was graded, one was given
/// their work back, one keeps a draft and one has nothing.
async fn standing(site: &Site, course: &Course) -> (Vec<Person>, String) {
    let people = learners(site, course, &["ana", "bea", "cris", "dana", "eli"]).await;
    let module = assignment(site, course, json!({ "drafts": true })).await;
    for person in &people[..3] {
        hand_in(site, &module, &person.session, "<p>One two</p>")
            .await
            .ok();
    }
    save(
        site,
        &module,
        &people[3].session,
        0,
        json!({ "text": "<p>Mine</p>" }),
    )
    .await
    .ok();
    grade(
        site,
        &module,
        &site.admin,
        (&people[1], 0),
        json!({ "value": "80" }),
    )
    .await
    .ok();
    give_back(site, &module, &site.admin, &people[2], "").await.ok();
    (people, module)
}

#[tokio::test]
async fn the_people_of_an_assignment_are_found_by_where_their_work_stands() {
    let site = site().await;
    let course = site.course("P1").await;
    let (people, module) = standing(&site, &course).await;
    let group = site.group(&course, "Blue", &[&people[0], &people[4]]).await;
    let seen = async |query: &str| {
        let page = site
            .get(&site.admin, &at(&module, &format!("/submissions{query}")))
            .await
            .ok()
            .body;
        assert_eq!(
            page["counts"],
            json!({ "expected": 5, "handed_in": 2, "to_grade": 1 }),
            "{query}: how everybody stands does not follow what is asked for"
        );
        page
    };
    let all = seen("").await;
    assert_eq!(names(&all), ["ana", "bea", "cris", "dana", "eli"]);
    let states: Vec<_> = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["state"].as_str())
        .collect();
    assert_eq!(
        states,
        [
            Some("submitted"),
            Some("submitted"),
            Some("returned"),
            Some("draft"),
            None
        ]
    );
    assert_eq!(
        (&all["items"][1]["grade"], &all["items"][0]["words"]),
        (&json!("80"), &json!(2))
    );
    assert_eq!(
        all["items"][3]["words"],
        json!(0),
        "a draft is told, not what it has"
    );
    for (query, expected) in [
        ("?standing=handed_in", &["ana", "bea"][..]),
        ("?standing=to_grade", &["ana"]),
        ("?standing=graded", &["bea"]),
        ("?standing=returned", &["cris"]),
        ("?standing=missing", &["cris", "dana", "eli"]),
        ("?search=da", &["dana"]),
        ("?standing=missing&search=el", &["eli"]),
    ] {
        assert_eq!(names(&seen(query).await), expected, "{query}");
    }
    let first = seen("?limit=2").await;
    assert_eq!((names(&first), &first["total"]), (vec!["ana", "bea"], &json!(5)));
    let next = format!("?limit=2&after={}", first["next"].as_str().unwrap());
    assert_eq!(names(&seen(&next).await), ["cris", "dana"]);

    let blue = site
        .get(&site.admin, &at(&module, &format!("/submissions?group={group}")))
        .await
        .ok()
        .body;
    assert_eq!(names(&blue), ["ana", "eli"]);
    assert_eq!(
        blue["counts"],
        json!({ "expected": 2, "handed_in": 1, "to_grade": 1 })
    );
    let refused = site.get(&people[0].session, &at(&module, "/submissions")).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    assert_eq!(read(&site, &module, &site.admin).await["counts"]["to_grade"], 1);
    site.drop().await;
}

#[tokio::test]
async fn whoever_grades_goes_from_one_to_the_next_of_those_they_asked_for() {
    let site = site().await;
    let course = site.course("P3").await;
    let (people, module) = standing(&site, &course).await;
    for (query, at_work, expected) in [
        ("", 1, ("ana", "cris", json!(2), 5)),
        ("?standing=missing", 3, ("cris", "eli", json!(2), 3)),
        ("?standing=to_grade", 0, ("", "", json!(1), 1)),
        ("?standing=to_grade", 1, ("ana", "", json!(null), 1)),
        ("?standing=missing", 1, ("", "cris", json!(null), 3)),
    ] {
        let path = format!("/submissions/{}/around{query}", people[at_work].id);
        let around = site.get(&site.admin, &at(&module, &path)).await.ok().body;
        assert_eq!(
            (
                around["previous"]["name"].as_str().unwrap_or_default(),
                around["next"]["name"].as_str().unwrap_or_default(),
                around["place"].clone(),
                around["total"].as_i64().unwrap()
            ),
            expected,
            "{query}, from {at_work}"
        );
    }
    site.drop().await;
}

#[tokio::test]
async fn the_list_of_activities_tells_how_the_work_stands() {
    let site = site().await;
    let course = site.course("P2").await;
    let people = learners(&site, &course, &["ana", "bea", "cris", "dana"]).await;
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    for person in &people[..2] {
        hand_in(&site, &module, &person.session, "<p>One</p>").await.ok();
    }
    give_back(&site, &module, &site.admin, &people[1], "").await.ok();
    save(
        &site,
        &module,
        &people[2].session,
        0,
        json!({ "text": "<p>Mine</p>" }),
    )
    .await
    .ok();
    let path = format!("/activities/courses/{}/overview", course.id);
    let told = async |session: &str| {
        let overview = site.get(session, &path).await.ok().body;
        overview.to_string()
    };
    for (person, mine) in people.iter().zip(["handed_in", "returned", "started", "nothing"]) {
        let overview = told(&person.session).await;
        assert!(overview.contains(&format!("\"{mine}\"")), "{mine}: {overview}");
    }
    let overview = told(&site.admin).await;
    assert!(
        overview.contains("\"handed_in\":1") && overview.contains("\"to_grade\":1"),
        "{overview}"
    );
    site.drop().await;
}
