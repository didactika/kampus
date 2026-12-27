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

//! What people are told: whoever grades, when they ask for it, that work arrived; and its author, that it was given back,
//! that something was said of it, that their dates are others or that little time is left.

use kampus_activity_assignment::Assignments;
use kampus_common::{Clock, SystemClock, Timestamp};
use serde_json::{Value, json};

use super::support::site::{Person, Site, site};
use super::world::{TYPE, assignment, at, give_back, grade, hand_in, learners};

/// Long after.
const FUTURE: &str = "2126-01-01T00:00:00Z";

/// What somebody was told of an assignment, the last first, without the name of the plugin.
async fn told(site: &Site, person: &Person) -> Vec<String> {
    site.deliver_events().await;
    let inbox = site.get(&person.session, "/notify/inbox").await.ok().body;
    inbox["notifications"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| {
            assert_eq!(one["payload"]["about"], "My summer");
            let code = one["type"].as_str()?.strip_prefix(TYPE)?;
            Some(code.trim_start_matches('.').to_owned())
        })
        .collect()
}

/// A moment some hours from now.
fn hours(hours: i64) -> Value {
    let at = SystemClock.now().as_offset_date_time() + time::Duration::hours(hours);
    json!(Timestamp::from_offset_date_time(at))
}

#[tokio::test]
async fn whoever_grades_is_told_of_what_arrives_when_they_ask_for_it() {
    let site = site().await;
    let course = site.course("T1").await;
    let people = learners(&site, &course, &["ana", "bea"]).await;
    let teachers = [site.person("teo").await, site.person("tess").await];
    site.enrol(&course, "teacher", &teachers.iter().collect::<Vec<_>>())
        .await;
    site.work_apart(&course).await;
    site.role_value(&course, "teacher", "courses.groups.access_all", "deny")
        .await;
    site.group(&course, "Blue", &[&people[0], &teachers[0]]).await;
    site.group(&course, "Red", &[&people[1], &teachers[1]]).await;
    let module = assignment(&site, &course, json!({})).await;
    hand_in(&site, &module, &people[0].session, "<p>One</p>")
        .await
        .ok();
    for teacher in &teachers {
        assert_eq!(
            told(&site, teacher).await,
            [""; 0],
            "nobody is told unless they ask"
        );
        site.put(
            &teacher.session,
            "/notify/preferences/activity_assignment.work_handed_in/inbox",
            json!({ "enabled": true }),
        )
        .await
        .ok();
    }
    hand_in(&site, &module, &people[1].session, "<p>One</p>")
        .await
        .ok();
    assert_eq!(told(&site, &teachers[0]).await, [""; 0], "of the other group");
    assert_eq!(told(&site, &teachers[1]).await, ["work_handed_in"]);
    assert_eq!(told(&site, &people[1]).await, [""; 0], "nor its author");
    site.drop().await;
}

#[tokio::test]
async fn an_author_is_told_what_was_done_with_their_work_and_only_what_they_may_read() {
    let site = site().await;
    let course = site.course("T2").await;
    let ana = learners(&site, &course, &["ana"]).await.remove(0);
    let module = assignment(&site, &course, json!({ "max_grade": 10 })).await;
    hand_in(&site, &module, &ana.session, "<p>One</p>").await.ok();
    let grading = async |version: i64, grading: Value| {
        grade(&site, &module, &site.admin, (&ana, version), grading)
            .await
            .ok();
    };
    grading(0, json!({ "value": 7, "feedback": "<p>Good</p>" })).await;
    assert_eq!(
        told(&site, &ana).await,
        [""; 0],
        "the gradebook tells of the grade"
    );
    grading(1, json!({ "value": 7, "feedback": "<p>Good</p>" })).await;
    assert_eq!(told(&site, &ana).await, [""; 0], "nothing new was said");
    grading(2, json!({ "value": 7, "feedback": "<p>Very good</p>" })).await;
    assert_eq!(told(&site, &ana).await, ["work_commented"]);
    give_back(&site, &module, &site.admin, &ana, "Go on").await.ok();
    assert_eq!(told(&site, &ana).await, ["work_returned", "work_commented"]);
    let hidden = json!({ "visibility": { "mode": "hidden" } });
    let answer = site.change(&module, hidden).await;
    assert!(answer.status.is_success(), "{answer:?}");
    grading(3, json!({ "value": 7, "feedback": "<p>Not to be read yet</p>" })).await;
    assert_eq!(
        told(&site, &ana).await.len(),
        2,
        "what they do not see is not told"
    );
    site.drop().await;
}

#[tokio::test]
async fn whoever_is_given_other_dates_is_told_once_and_nobody_is_told_that_theirs_ended() {
    let site = site().await;
    let course = site.course("T3").await;
    let people = learners(&site, &course, &["ana", "bea", "cris"]).await;
    let group = site.group(&course, "Blue", &[&people[2]]).await;
    let module = assignment(&site, &course, json!({ "due_at": hours(100) })).await;
    let give = async |person: &Person, version: i64, dates: Value| {
        let path = at(&module, &format!("/submissions/{}/dates", person.id));
        site.put_version(&site.admin, &path, &json!(version), dates)
            .await
            .ok();
    };
    give(&people[0], 0, json!({ "due_at": FUTURE })).await;
    give(
        &people[0],
        1,
        json!({ "due_at": FUTURE, "reason": "Another reason" }),
    )
    .await;
    give(&people[1], 0, json!({ "closed": true })).await;
    give(&people[1], 1, json!({})).await;
    let path = format!("/activities/course-modules/{module}/exceptions/groups/{group}");
    site.put_version(&site.admin, &path, &json!(0), json!({ "due_at": FUTURE }))
        .await
        .ok();
    assert_eq!(told(&site, &people[0]).await, ["dates_given"]);
    assert_eq!(told(&site, &people[1]).await, [""; 0]);
    assert_eq!(told(&site, &people[2]).await, ["dates_given"]);
    site.drop().await;
}

#[tokio::test]
async fn those_who_have_not_handed_in_are_told_a_day_before_by_the_date_of_each() {
    let site = site().await;
    let course = site.course("T4").await;
    let people = learners(&site, &course, &["ana", "bea", "cris", "dora"]).await;
    let module = assignment(&site, &course, json!({ "due_at": hours(20) })).await;
    let far = assignment(&site, &course, json!({ "due_at": hours(40) })).await;
    hand_in(&site, &module, &people[0].session, "<p>One</p>")
        .await
        .ok();
    let give = async |module: &str, person: &Person, dates: Value| {
        let path = at(module, &format!("/submissions/{}/dates", person.id));
        site.put_version(&site.admin, &path, &json!(0), dates).await.ok();
    };
    give(&module, &people[1], json!({ "due_at": FUTURE })).await;
    give(&far, &people[3], json!({ "due_at": hours(10) })).await;
    let assignments = site.context.service::<Assignments>().unwrap();
    assert_eq!(
        assignments.tell_due_soon(&site.context).await.unwrap(),
        3,
        "two who have not handed in, and whoever has less time in the other"
    );
    assert_eq!(assignments.tell_due_soon(&site.context).await.unwrap(), 0, "once");
    let soon = async |person: &Person| {
        let told = told(&site, person).await;
        told.iter().filter(|code| *code == "due_soon").count()
    };
    for (person, times) in people.iter().zip([0, 0, 1, 2]) {
        assert_eq!(soon(person).await, times);
    }

    let hidden = assignment(&site, &course, json!({ "due_at": hours(20) })).await;
    let answer = site
        .change(&hidden, json!({ "visibility": { "mode": "hidden" } }))
        .await;
    assert!(answer.status.is_success(), "{answer:?}");
    assert_eq!(assignments.tell_due_soon(&site.context).await.unwrap(), 0);
    site.drop().await;
}
