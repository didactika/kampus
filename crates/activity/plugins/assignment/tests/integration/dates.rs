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
use serde_json::json;

use super::support::site::site;
use super::world::{assignment, give_back, hand_in, learners, read, refused, save, work_of};

/// Long ago.
const PAST: &str = "2020-01-01T00:00:00Z";

/// Long after.
const FUTURE: &str = "2126-01-01T00:00:00Z";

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
    let close = async |at: String| {
        site.change(&module, json!({ "settings": { "cutoff_at": at } }))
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
