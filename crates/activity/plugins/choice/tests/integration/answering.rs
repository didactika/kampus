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

//! Choosing for oneself: once, again, several at once, and only within its dates.

use axum::http::StatusCode;
use kampus_activity::TakingPartAsk;
use serde_json::json;

use super::support::site::site;
use super::world::{FRIDAY, MONDAY, TUESDAY, choice, choose, days, learners, read};

#[tokio::test]
async fn a_learner_chooses_changes_and_takes_back_and_the_activity_follows() {
    let site = site().await;
    let course = site.course("C1").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = choice(&site, &course, 0, json!({})).await;

    let before = read(&site, &module, &lea.session).await;
    assert_eq!(
        (&before["may_answer"], &before["mine"]),
        (&json!(true), &json!([]))
    );
    let chosen = choose(&site, &module, &lea.session, &[MONDAY]).await.ok().body;
    assert_eq!(chosen["mine"], json!([MONDAY]));
    assert_eq!(
        (&chosen["may_answer"], &chosen["may_withdraw"]),
        (&json!(true), &json!(true))
    );
    let changed = choose(&site, &module, &lea.session, &[TUESDAY]).await.ok().body;
    assert_eq!(
        changed["mine"],
        json!([TUESDAY]),
        "it takes the place of the other"
    );
    let back = choose(&site, &module, &lea.session, &[]).await.ok().body;
    assert_eq!((&back["mine"], &back["answered_at"]), (&json!([]), &json!(null)));

    let two = choose(&site, &module, &lea.session, &[MONDAY, TUESDAY]).await;
    assert_eq!(
        (two.status, two.code()),
        (StatusCode::UNPROCESSABLE_ENTITY, "activity_choice.only_one")
    );
    let other = choose(
        &site,
        &module,
        &lea.session,
        &["018f0000-0000-7000-8000-00000000000f"],
    )
    .await;
    assert_eq!(
        (other.status, other.code()),
        (StatusCode::UNPROCESSABLE_ENTITY, "activity_choice.option_unknown")
    );
    site.drop().await;
}

#[tokio::test]
async fn several_are_chosen_together_and_what_stays_keeps_its_date() {
    let site = site().await;
    let course = site.course("C2").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = choice(&site, &course, 0, json!({ "several": true })).await;
    choose(&site, &module, &lea.session, &[MONDAY, FRIDAY, MONDAY])
        .await
        .ok();
    let kept = choose(&site, &module, &lea.session, &[FRIDAY]).await.ok().body;
    assert_eq!(kept["mine"], json!([FRIDAY]));
    site.drop().await;
}

#[tokio::test]
async fn an_answer_that_may_not_change_stays_as_it_is() {
    let site = site().await;
    let course = site.course("C3").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = choice(&site, &course, 0, json!({ "change": false })).await;
    let chosen = choose(&site, &module, &lea.session, &[MONDAY]).await.ok().body;
    assert_eq!(
        (&chosen["may_answer"], &chosen["may_withdraw"]),
        (&json!(false), &json!(false))
    );
    choose(&site, &module, &lea.session, &[MONDAY]).await.ok();
    for options in [&[TUESDAY][..], &[]] {
        let refused = choose(&site, &module, &lea.session, options).await;
        assert_eq!(
            (refused.status, refused.code()),
            (StatusCode::CONFLICT, "activity_choice.answered")
        );
    }
    site.drop().await;
}

#[tokio::test]
async fn nobody_answers_before_it_opens_or_after_it_closes() {
    let site = site().await;
    let course = site.course("C4").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    for (dates, window, code) in [
        (
            json!({ "opens_at": "2126-01-01T00:00:00Z" }),
            "early",
            "activity_choice.not_open",
        ),
        (
            json!({ "closes_at": "2020-01-01T00:00:00Z" }),
            "closed",
            "activity_choice.closed",
        ),
    ] {
        let module = choice(&site, &course, 0, dates).await;
        let found = read(&site, &module, &lea.session).await;
        assert_eq!(
            (&found["window"], &found["may_answer"]),
            (&json!(window), &json!(false))
        );
        assert_eq!(
            found["options"].as_array().unwrap().len(),
            3,
            "its options are read"
        );
        let refused = choose(&site, &module, &lea.session, &[MONDAY]).await;
        assert_eq!((refused.status, refused.code()), (StatusCode::CONFLICT, code));
    }
    site.drop().await;
}

#[tokio::test]
async fn an_option_somebody_chose_is_kept_and_one_nobody_chose_goes() {
    let site = site().await;
    let course = site.course("C5").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = choice(&site, &course, 0, json!({})).await;
    choose(&site, &module, &lea.session, &[MONDAY]).await.ok();
    let all = days(0, &json!({}));
    let without = |id: &str| {
        let options = all["options"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["id"] != id);
        json!({ "settings": { "options": options.collect::<Vec<_>>() } })
    };
    let refused = site.change(&module, without(MONDAY)).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::CONFLICT, "activity_choice.option_chosen")
    );
    site.change(&module, without(FRIDAY)).await.ok();
    let empty = json!({ "settings": { "options": [{ "id": MONDAY, "text": " ", "places": 0 }] } });
    let refused = site.change(&module, empty).await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::UNPROCESSABLE_ENTITY, "activity_choice.option_empty")
    );
    let found = read(&site, &module, &lea.session).await;
    assert_eq!(found["options"].as_array().unwrap().len(), 2);
    assert_eq!(found["mine"], json!([MONDAY]));
    site.drop().await;
}

#[tokio::test]
async fn whoever_chose_took_part_and_whoever_took_it_back_did_not() {
    let site = site().await;
    let course = site.course("C9").await;
    let people = learners(&site, &course, &["lea", "tom", "ana"]).await;
    let module = choice(&site, &course, 0, json!({ "several": true })).await;
    choose(&site, &module, &people[0].session, &[MONDAY, TUESDAY])
        .await
        .ok();
    choose(&site, &module, &people[1].session, &[MONDAY]).await.ok();
    choose(&site, &module, &people[1].session, &[]).await.ok();

    let declared = kampus_activity_choice::MODULE.activity_types[0]
        .taking_part
        .unwrap();
    let took_part = (declared.read)(TakingPartAsk {
        module: module.parse().unwrap(),
        services: &site.context,
    })
    .await
    .unwrap()
    .unwrap();
    let who: Vec<String> = took_part.keys().map(ToString::to_string).collect();
    assert_eq!(who, [people[0].id.to_string()]);
    site.drop().await;
}
