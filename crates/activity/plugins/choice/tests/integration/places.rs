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

//! The places of an option: how many are left, and never one more than there are.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{MONDAY, TUESDAY, choice, choose, choose_for, learners, read};

#[tokio::test]
async fn an_option_without_places_is_full_and_its_place_comes_back() {
    let site = site().await;
    let course = site.course("P1").await;
    let people = learners(&site, &course, &["lea", "max"]).await;
    let module = choice(&site, &course, 1, json!({})).await;
    choose(&site, &module, &people[0].session, &[MONDAY]).await.ok();
    let found = read(&site, &module, &people[1].session).await;
    let monday = &found["options"][0];
    assert_eq!((&monday["left"], &monday["full"]), (&json!(0), &json!(true)));
    let refused = choose(&site, &module, &people[1].session, &[MONDAY]).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::CONFLICT, "activity_choice.option_full")
    );
    assert_eq!(refused.body["params"]["option"], MONDAY, "{refused:?}");

    choose(&site, &module, &people[0].session, &[TUESDAY]).await.ok();
    choose(&site, &module, &people[1].session, &[MONDAY]).await.ok();

    site.change(&module, json!({ "settings": { "show_left": false } }))
        .await
        .ok();
    let found = read(&site, &module, &people[0].session).await;
    let monday = &found["options"][0];
    assert_eq!(
        (&monday["left"], &monday["full"]),
        (&json!(null), &json!(true)),
        "full is always told"
    );
    site.drop().await;
}

#[tokio::test]
async fn people_who_choose_at_once_never_take_more_places_than_there_are() {
    let site = site().await;
    let course = site.course("P2").await;
    let names = ["ana", "bea", "cris", "dan", "eva", "fran", "gus", "hugo"];
    let people = learners(&site, &course, &names).await;
    let module = choice(&site, &course, 3, json!({})).await;
    let done = std::sync::Arc::new(site);
    let mut waiting = tokio::task::JoinSet::new();
    for person in people {
        let (site, module) = (done.clone(), module.clone());
        waiting.spawn(async move { choose(&site, &module, &person.session, &[MONDAY]).await.status });
    }
    let statuses = waiting.join_all().await;
    let took = statuses.iter().filter(|s| **s == StatusCode::OK).count();
    let full = statuses.iter().filter(|s| **s == StatusCode::CONFLICT).count();
    assert_eq!((took, full), (3, 5), "{statuses:?}");
    std::sync::Arc::into_inner(done).unwrap().drop().await;
}

#[tokio::test]
async fn people_put_together_take_places_too_and_all_or_nobody_is_put() {
    let site = site().await;
    let course = site.course("P3").await;
    let people = learners(&site, &course, &["lea", "max", "noa"]).await;
    let module = choice(&site, &course, 2, json!({})).await;
    let all: Vec<_> = people.iter().collect();
    let refused = choose_for(&site, &module, &site.admin, &all, &[MONDAY]).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::CONFLICT, "activity_choice.option_full")
    );
    assert_eq!(read(&site, &module, &people[0].session).await["mine"], json!([]));
    choose_for(&site, &module, &site.admin, &all[..2], &[MONDAY])
        .await
        .ok();
    choose_for(&site, &module, &site.admin, &all[..2], &[MONDAY])
        .await
        .ok();
    assert_eq!(
        read(&site, &module, &people[0].session).await["mine"],
        json!([MONDAY])
    );
    site.drop().await;
}
