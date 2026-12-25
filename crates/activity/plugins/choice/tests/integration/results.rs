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
use super::world::{MONDAY, TUESDAY, choice, choose, choose_for, learners, names, read};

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
    let shown = choice(&site, &course, 0, json!({ "named": true })).await;
    for person in &people {
        for one in [&module, &shown] {
            choose(&site, one, &person.session, &[MONDAY]).await.ok();
        }
    }
    let monday = format!("/activity_choice/choices/{module}/options/{MONDAY}/people");
    let hidden = site.get(&people[0].session, &monday).await;
    assert_eq!(
        (hidden.status, hidden.code()),
        (StatusCode::FORBIDDEN, "activity_choice.names_hidden")
    );
    let told = async |one: &str| read(&site, one, &people[0].session).await["results"]["tell_names"].clone();
    assert_eq!(told(&module).await, false);
    let all = site.get(&site.admin, &monday).await.ok().body;
    assert_eq!(names(&all), ["ana", "bea", "cris"], "teachers read them always");

    assert_eq!(
        told(&shown).await,
        true,
        "who chooses knows that their name is seen"
    );
    let monday = format!("/activity_choice/choices/{shown}/options/{MONDAY}/people");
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
    let unknown = format!("/activity_choice/choices/{shown}/options/{shown}/people");
    let gone = site.get(&site.admin, &unknown).await;
    assert_eq!(
        (gone.status, gone.code()),
        (StatusCode::NOT_FOUND, "activity_choice.option_unknown")
    );
    site.drop().await;
}

#[tokio::test]
async fn names_nobody_was_told_of_are_not_shown_later() {
    let site = site().await;
    let course = site.course("R4").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let refused = async |module: &str, settings: Value| {
        let answer = site.change(module, json!({ "settings": settings })).await;
        let field = answer.body["fields"][0]["field"].as_str().unwrap_or_default();
        (answer.status.as_u16(), answer.code().to_owned(), field.to_owned())
    };
    let promised = |field: &str| (422, "activity_choice.names_promised".to_owned(), field.to_owned());

    let plain = choice(&site, &course, 0, json!({})).await;
    site.change(&plain, json!({ "settings": { "named": true } }))
        .await
        .ok();
    site.change(&plain, json!({ "settings": { "named": false } }))
        .await
        .ok();
    choose(&site, &plain, &lea.session, &[MONDAY]).await.ok();
    assert_eq!(
        refused(&plain, json!({ "named": true })).await,
        promised("settings.named")
    );
    site.change(&plain, json!({ "settings": { "results": "always" } }))
        .await
        .ok();

    let never = choice(&site, &course, 0, json!({ "named": true, "results": "never" })).await;
    choose(&site, &never, &lea.session, &[MONDAY]).await.ok();
    assert_eq!(
        refused(&never, json!({ "results": "after_closing" })).await,
        promised("settings.results")
    );
    site.change(
        &never,
        json!({ "settings": { "results": "always", "named": false } }),
    )
    .await
    .ok();

    let told = choice(&site, &course, 0, json!({ "named": true })).await;
    choose(&site, &told, &lea.session, &[MONDAY]).await.ok();
    site.change(&told, json!({ "settings": { "results": "always" } }))
        .await
        .ok();
    site.change(&told, json!({ "settings": { "named": false } }))
        .await
        .ok();
    assert_eq!(
        refused(&told, json!({ "named": true })).await.0,
        422,
        "nor back again"
    );

    choose_for(&site, &plain, &site.admin, &[&lea], &[]).await.ok();
    site.change(&plain, json!({ "settings": { "named": true } }))
        .await
        .ok();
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
