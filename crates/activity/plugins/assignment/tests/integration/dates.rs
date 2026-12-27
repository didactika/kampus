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

//! When work may be handed in: before it opens, past the due date, past the last moment, and for whoever has more time.

use axum::http::StatusCode;
use kampus_common::{Clock, SystemClock};
use serde_json::{Value, json};

use super::support::site::site;
use super::world::{assignment, at, give_back, hand_in, learners, read, refused, save, work_of};

/// Long ago.
const PAST: &str = "2020-01-01T00:00:00Z";

/// Long after.
const FUTURE: &str = "2126-01-01T00:00:00Z";

/// Before that.
const SOON: &str = "2125-01-01T00:00:00Z";

#[tokio::test]
async fn nobody_hands_in_before_it_opens_or_after_the_last_moment() {
    let site = site().await;
    let course = site.course("D1").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    for (dates, code) in [
        (json!({ "opens_at": FUTURE }), "not_open"),
        (json!({ "due_at": PAST, "cutoff_at": PAST }), "ended"),
    ] {
        let module = assignment(&site, &course, dates).await;
        assert_eq!(read(&site, &module, &lea.session).await["mine"]["closed"], code);
        let answer = hand_in(&site, &module, &lea.session, "<p>One</p>").await;
        refused(&answer, StatusCode::CONFLICT, code);
    }
    site.drop().await;
}

#[tokio::test]
async fn work_past_the_due_date_is_late_unless_its_author_has_more_time() {
    let site = site().await;
    let course = site.course("D2").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let group = site.group(&course, "Blue", &[&people[2]]).await;
    let module = assignment(&site, &course, json!({ "due_at": PAST })).await;
    let path = format!("/activities/course-modules/{module}/exceptions");
    for target in [format!("accounts/{}", people[1].id), format!("groups/{group}")] {
        let more = json!({ "due_at": FUTURE, "reason": "More time" });
        site.put_version(&site.admin, &format!("{path}/{target}"), &json!(0), more)
            .await
            .ok();
    }
    for (person, late) in people.iter().zip([true, false, false]) {
        let sent = hand_in(&site, &module, &person.session, "<p>One</p>").await.ok();
        assert_eq!(sent.body["mine"]["work"]["late"], late);
        let seen = work_of(&site, &module, &site.admin, person).await.ok().body;
        assert_eq!(seen["work"]["late"], late);
    }
    let listed = site
        .get(
            &site.admin,
            &format!("/activity_assignment/assignments/{module}/submissions"),
        )
        .await
        .ok()
        .body;
    let late: Vec<_> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["late"].as_bool().unwrap())
        .collect();
    assert_eq!(late, [true, false, false], "in the list too, by name");
    site.drop().await;
}

#[tokio::test]
async fn work_given_back_after_the_last_moment_is_open_until_a_later_one() {
    let site = site().await;
    let course = site.course("D3").await;
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    hand_in(&site, &module, &lea.session, "<p>One</p>").await.ok();
    let close = async |moment: String| {
        site.change(&module, json!({ "settings": { "cutoff_at": moment } }))
            .await
            .ok();
    };
    close(PAST.to_owned()).await;
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["closed"],
        "ended"
    );
    give_back(&site, &module, &site.admin, &lea, "Say more")
        .await
        .ok();
    assert_eq!(
        read(&site, &module, &lea.session).await["mine"]["closed"],
        json!(null)
    );
    close(SystemClock.now().to_string()).await;
    let answer = save(&site, &module, &lea.session, 2, json!({ "text": "<p>Two</p>" })).await;
    refused(&answer, StatusCode::CONFLICT, "ended");
    site.drop().await;
}

#[tokio::test]
async fn a_person_has_other_dates_from_the_list_and_whoever_changes_them_read_the_ones_there_are() {
    let site = site().await;
    let course = site.course("D4").await;
    let people = learners(&site, &course, &["ana", "bea"]).await;
    let due = json!({ "due_at": PAST, "cutoff_at": PAST });
    let module = assignment(&site, &course, due).await;
    let ana = &people[0];
    let path = at(&module, &format!("/submissions/{}/dates", ana.id));
    let set =
        async |version: i64, dates: Value| site.put_version(&site.admin, &path, &json!(version), dates).await;
    let answer = set(0, json!({ "due_at": FUTURE, "cutoff_at": SOON })).await;
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "dates_invalid");
    let more = json!({ "due_at": FUTURE, "cutoff_at": FUTURE, "reason": "Was in hospital" });
    let told = set(0, more.clone()).await.ok().body;
    assert_eq!(told["own_dates"]["closed"], false);
    assert_eq!(told["dates_version"], 1);
    refused(&set(0, more).await, StatusCode::PRECONDITION_FAILED, "changed");
    hand_in(&site, &module, &ana.session, "<p>One</p>").await.ok();
    let answer = hand_in(&site, &module, &people[1].session, "<p>One</p>").await;
    refused(&answer, StatusCode::CONFLICT, "ended");

    let teacher = site.person("teo").await;
    site.enrol(&course, "non_editing_teacher", &[&teacher]).await;
    let listed = site
        .get(&teacher.session, &at(&module, "/submissions"))
        .await
        .ok()
        .body;
    assert_eq!(listed["items"][0]["own_dates"]["due_at"], FUTURE);
    assert_eq!(
        listed["items"][0]["own_dates"]["reason"],
        Value::Null,
        "why is not for everybody"
    );
    assert_eq!(listed["items"][1]["own_dates"], Value::Null);
    assert_eq!(read(&site, &module, &teacher.session).await["moves_dates"], false);
    let answer = site
        .put_version(&teacher.session, &path, &json!(1), json!({ "closed": true }))
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);

    let told = set(1, json!({})).await.ok().body;
    assert_eq!(
        (&told["own_dates"], &told["dates_version"]),
        (&Value::Null, &json!(0))
    );
    assert_eq!(told["due_at"], PAST, "those of the assignment again");
    site.drop().await;
}

#[tokio::test]
async fn an_assignment_without_dates_is_closed_for_one_person_and_opened_again() {
    let site = site().await;
    let course = site.course("D5").await;
    let people = learners(&site, &course, &["ana", "bea"]).await;
    let module = assignment(&site, &course, json!({ "drafts": true })).await;
    let ana = &people[0];
    save(&site, &module, &ana.session, 0, json!({ "text": "<p>Half</p>" }))
        .await
        .ok();
    let path = at(&module, &format!("/submissions/{}/dates", ana.id));
    let told = site
        .put_version(&site.admin, &path, &json!(0), json!({ "closed": true }))
        .await
        .ok()
        .body;
    assert_eq!(told["own_dates"]["closed"], true);
    assert_eq!(told["work"]["text"], "<p>Half</p>", "what they had is read now");
    let answer = hand_in(&site, &module, &ana.session, "<p>One</p>").await;
    refused(&answer, StatusCode::CONFLICT, "ended");
    hand_in(&site, &module, &people[1].session, "<p>One</p>")
        .await
        .ok();
    site.put_version(&site.admin, &path, &json!(1), json!({ "closed": false }))
        .await
        .ok();
    hand_in(&site, &module, &ana.session, "<p>One</p>").await.ok();
    site.drop().await;
}
