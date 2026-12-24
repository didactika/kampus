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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The results: when learners see them, when there are too few, and who chose what.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::site;
use super::world::{MONDAY, TUESDAY, choice, choose, learners, names, read};

/// Whether the results are shown and how many people the first option has.
fn told(found: &Value) -> (&str, &Value) {
    (
        found["results"]["shown"].as_str().unwrap(),
        &found["options"][0]["answers"],
    )
}

#[tokio::test]
async fn learners_see_the_results_when_their_teacher_decided_and_teachers_always() {
    let site = site().await;
    let course = site.course("R1").await;
    let people = learners(&site, &course, &["ana", "bea", "cris", "dan"]).await;
    let module = choice(&site, &course, 0, json!({})).await;
    for person in &people[..2] {
        choose(&site, &module, &person.session, &[MONDAY]).await.ok();
    }
    let few = read(&site, &module, &people[0].session).await;
    assert_eq!(
        told(&few),
        ("too_few", &json!(null)),
        "two people could be told apart"
    );
    choose(&site, &module, &people[2].session, &[TUESDAY]).await.ok();
    let enough = read(&site, &module, &people[0].session).await;
    assert_eq!(told(&enough), ("shown", &json!(2)));
    assert_eq!(
        (&enough["results"]["people"], &enough["results"]["named"]),
        (&json!(3), &json!(false))
    );
    let waiting = read(&site, &module, &people[3].session).await;
    assert_eq!(
        told(&waiting),
        ("after_answering", &json!(null)),
        "who did not answer waits"
    );

    for (when, before) in [
        ("never", "never"),
        ("after_closing", "after_closing"),
        ("always", "shown"),
    ] {
        site.change(&module, json!({ "settings": { "results": when } }))
            .await
            .ok();
        let found = read(&site, &module, &people[3].session).await;
        assert_eq!(told(&found).0, before, "{when}");
        let teacher = read(&site, &module, &site.admin).await;
        assert_eq!(told(&teacher), ("shown", &json!(2)), "{when}");
    }
    site.change(
        &module,
        json!({ "settings": { "results": "after_closing", "closes_at": "2020-01-01T00:00:00Z" } }),
    )
    .await
    .ok();
    assert_eq!(told(&read(&site, &module, &people[3].session).await).0, "shown");
    site.drop().await;
}

#[tokio::test]
async fn names_are_read_only_where_they_are_shown() {
    let site = site().await;
    let course = site.course("R2").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let module = choice(&site, &course, 0, json!({})).await;
    for person in &people {
        choose(&site, &module, &person.session, &[MONDAY]).await.ok();
    }
    let monday = format!("/activity_choice/choices/{module}/options/{MONDAY}/people");
    let hidden = site.get(&people[0].session, &monday).await;
    assert_eq!(
        (hidden.status, hidden.code()),
        (StatusCode::FORBIDDEN, "activity_choice.names_hidden")
    );
    let told = async || read(&site, &module, &people[0].session).await["results"]["tell_names"].clone();
    assert_eq!(told().await, false);
    let all = site.get(&site.admin, &monday).await.ok().body;
    assert_eq!(names(&all), ["ana", "bea", "cris"], "teachers read them always");

    site.change(&module, json!({ "settings": { "named": true } }))
        .await
        .ok();
    assert_eq!(told().await, true, "who chooses knows that their name is seen");
    let page = site
        .get(&people[0].session, &format!("{monday}?limit=2"))
        .await
        .ok()
        .body;
    assert_eq!((names(&page), &page["total"]), (vec!["ana", "bea"], &json!(3)));
    let next = format!("{monday}?limit=2&after={}", page["next"].as_str().unwrap());
    assert_eq!(
        names(&site.get(&people[0].session, &next).await.ok().body),
        ["cris"]
    );
    let found = site
        .get(&people[0].session, &format!("{monday}?search=BE"))
        .await
        .ok()
        .body;
    assert_eq!(names(&found), ["bea"]);
    let unknown = format!("/activity_choice/choices/{module}/options/{module}/people");
    let gone = site.get(&site.admin, &unknown).await;
    assert_eq!(
        (gone.status, gone.code()),
        (StatusCode::NOT_FOUND, "activity_choice.option_unknown")
    );
    site.drop().await;
}

#[tokio::test]
async fn in_separate_groups_a_learner_counts_only_their_own() {
    let site = site().await;
    let course = site.course("R3").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    site.group(&course, "Red", &[&people[0], &people[1]]).await;
    site.group(&course, "Blue", &[&people[2]]).await;
    site.work_apart(&course).await;
    let module = choice(&site, &course, 0, json!({ "results": "always", "named": true })).await;
    for person in &people {
        choose(&site, &module, &person.session, &[MONDAY]).await.ok();
    }
    let found = read(&site, &module, &people[0].session).await;
    assert_eq!(told(&found), ("shown", &json!(2)));
    let monday = format!("/activity_choice/choices/{module}/options/{MONDAY}/people");
    let seen = site.get(&people[0].session, &monday).await.ok().body;
    assert_eq!(names(&seen), ["ana", "bea"]);
    site.drop().await;
}
