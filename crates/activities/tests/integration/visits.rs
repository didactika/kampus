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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// -----------------------------------------------------------------------------//! What a type asks of a course module: who opens it, whether it is open now, whose work somebody looks at, and what the
//! Visits: one line for each person, place and day of the campus; who leaves none, who sees those of others, how long
//! they are kept, and what of them is exported and erased.

use std::collections::BTreeMap;
use std::sync::Arc;

use kampus_access::{Actor, PrincipalId, Value, ViewAsId};
use kampus_activities::Activities;
use kampus_common::{ErrorKind, Result, Timestamp};
use kampus_courses::permissions::GROUPS_ACCESS_ALL;
use kampus_courses::{CourseId, Courses, Participants};
use serde_json::json;
use sqlx::Row;

use crate::opened::person;
use crate::rules::{World, world};

/// A course whose people have all left.
struct Nobody;

#[async_trait::async_trait]
impl Participants for Nobody {
    async fn takes_part(&self, _: CourseId, _: PrincipalId) -> Result<bool> {
        Ok(false)
    }

    async fn any(&self, _: CourseId) -> Result<bool> {
        Ok(false)
    }

    async fn accounts(&self, _: CourseId) -> Result<Vec<PrincipalId>> {
        Ok(Vec::new())
    }

    async fn since_among(
        &self,
        _: CourseId,
        _: &[PrincipalId],
    ) -> Result<BTreeMap<PrincipalId, Option<Timestamp>>> {
        Ok(BTreeMap::new())
    }

    async fn together(&self, _: PrincipalId, _: PrincipalId) -> Result<bool> {
        Ok(false)
    }
}

impl World {
    /// The visits kept, as place, day and how many times, from the first.
    async fn visits(&self) -> Vec<(bool, String, i32)> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "select course_module_id is null as whole, day::text as day, times from {}.visit order by first_at, id",
            self.db.prefix().schema("activities")
        )))
        .fetch_all(self.db.pool())
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get("whole"), r.get("day"), r.get("times")))
        .collect()
    }

    /// Moves every visit back in time.
    async fn age(&self, minutes: i32) {
        for (table, set) in [
            (
                "visit",
                "first_at = first_at - $1 * interval '1 minute', last_at = last_at - $1 * interval '1 minute'",
            ),
            ("last_visit", "at = at - $1 * interval '1 minute'"),
        ] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "update {}.{table} set {set}",
                self.db.prefix().schema("activities")
            )))
            .bind(minutes)
            .execute(self.db.pool())
            .await
            .unwrap();
        }
    }

    /// Sets a setting of a scope.
    async fn set(&self, key: &str, scope: kampus_access::ScopeId, value: serde_json::Value) {
        let access =
            kampus_access::Access::new(self.db.clone(), std::sync::Arc::new(kampus_common::SystemClock));
        kampus_settings::Settings::new(self.db.clone(), access)
            .set(&self.admin, key, scope, value, false, None)
            .await
            .unwrap();
    }

    /// The day it is in a time zone, as the database counts it.
    async fn day_in(&self, zone: &str) -> String {
        sqlx::query_scalar("select (now() at time zone $1)::date::text")
            .bind(zone)
            .fetch_one(self.db.pool())
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn a_visit_is_one_line_for_each_place_and_day_and_a_minute_apart_is_another_one() {
    let w = world().await;
    let page = w.add_page(&w.first, "Welcome").await;
    let today = w.day_in("UTC").await;
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    w.activities.visited(&page, person(&w.learner)).await.unwrap();
    assert_eq!(
        w.visits().await,
        vec![(true, today.clone(), 1), (false, today.clone(), 1)],
        "read again at once it is the same visit"
    );

    w.age(2).await;
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    assert_eq!(
        w.visits().await,
        vec![(true, today.clone(), 2), (false, today, 1)]
    );
    w.drop().await;
}

#[tokio::test]
async fn the_day_of_a_visit_is_the_one_of_the_campus() {
    let w = world().await;
    // Between these two it is always another day.
    for zone in ["Pacific/Kiritimati", "Pacific/Pago_Pago"] {
        w.set("customise.time_zone", w.course.campus, json!(zone)).await;
        w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
        let day = w.day_in(zone).await;
        assert!(w.visits().await.iter().any(|(_, kept, _)| *kept == day), "{zone}");
    }
    assert_eq!(w.visits().await.len(), 2, "two days, two lines");
    w.drop().await;
}

#[tokio::test]
async fn whoever_does_not_enter_and_whoever_sees_it_as_another_role_leaves_no_visit() {
    let w = world().await;
    let as_learner = Actor::ViewAs(person(&w.admin), ViewAsId::generate());
    assert_eq!(
        w.activities
            .visit_course(&as_learner, w.course.id)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );
    let stranger = Actor::Principal(PrincipalId::generate());
    assert_eq!(
        w.activities
            .visit_course(&stranger, w.course.id)
            .await
            .unwrap_err()
            .code(),
        "courses.course_not_found"
    );
    assert_eq!(
        w.activities
            .visit_course(&w.learner, CourseId::generate())
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::NotFound
    );
    assert_eq!(w.visits().await.len(), 0);
    w.drop().await;
}

#[tokio::test]
async fn the_last_visit_of_others_is_told_with_its_permission_and_in_separate_groups_of_ones_own() {
    let w = world().await;
    let (lea, boss) = (person(&w.learner), person(&w.admin));
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    assert_eq!(
        w.activities
            .last_visits(&w.learner, w.course.id, &[lea])
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied,
        "a learner does not see it, not even of themselves"
    );
    let told = w
        .activities
        .last_visits(&w.admin, w.course.id, &[lea, boss])
        .await
        .unwrap();
    assert_eq!(told.visits.len(), 1, "of whoever has none, nothing is said");
    assert_eq!(told.visits[0].account, lea);
    assert!(told.since <= told.visits[0].at);

    // An assistant who holds the permission, in a course of separate groups.
    let access = kampus_access::Access::new(w.db.clone(), std::sync::Arc::new(kampus_common::SystemClock));
    let assistant = PrincipalId::generate();
    access.create_principal(assistant, w.course.campus).await.unwrap();
    let role = {
        let mut conn = w.db.pool().acquire().await.unwrap();
        access
            .campus_role_in(&mut conn, w.course.campus, "non_editing_teacher")
            .await
            .unwrap()
    };
    access
        .grant_for_module("enrol", role, w.course.scope, assistant, None)
        .await
        .unwrap();
    access
        .set_override(
            &w.admin,
            w.course.scope,
            role,
            GROUPS_ACCESS_ALL,
            Some(Value::Deny),
        )
        .await
        .unwrap();
    let assistant = Actor::Principal(assistant);
    let seen = async || {
        w.activities
            .last_visits(&assistant, w.course.id, &[lea])
            .await
            .unwrap()
            .visits
            .len()
    };
    assert_eq!(seen().await, 1);
    w.group("Red", true).await;
    w.set_group_mode(w.course.scope, "separate").await;
    assert_eq!(
        seen().await,
        0,
        "the learner is in a group the assistant is not in"
    );
    w.drop().await;
}

#[tokio::test]
async fn visits_are_kept_as_long_as_the_campus_says_and_the_last_one_stays_with_whoever_takes_part() {
    let w = world().await;
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    w.age(60 * 24 * 40).await;
    assert_eq!(w.activities.purge_visits().await.unwrap(), 0, "a year by default");
    w.set("activities.visit_retention_days", w.course.campus, json!(0))
        .await;
    assert_eq!(w.activities.purge_visits().await.unwrap(), 0, "zero keeps them");
    w.set("activities.visit_retention_days", w.course.campus, json!(30))
        .await;
    assert_eq!(w.activities.purge_visits().await.unwrap(), 1);
    assert_eq!(w.visits().await.len(), 0);
    let told = w
        .activities
        .last_visits(&w.admin, w.course.id, &[person(&w.learner)])
        .await
        .unwrap();
    assert_eq!(told.visits.len(), 1);
    w.drop().await;
}

#[tokio::test]
async fn of_whoever_left_the_last_visit_goes_too_once_it_is_older_than_what_the_campus_keeps() {
    let w = world().await;
    let kept = async || w.activities.visits_of(person(&w.learner)).await.unwrap()["last_visit"].clone();
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    let access = kampus_access::Access::new(w.db.clone(), Arc::new(kampus_common::SystemClock));
    let left = Activities::new(
        w.db.clone(),
        access.clone(),
        Courses::new(
            w.db.clone(),
            access,
            Arc::new(kampus_common::SystemClock),
            Arc::new(Nobody),
        ),
        w.files.clone(),
    );
    left.purge_visits().await.unwrap();
    assert_eq!(
        kept().await.as_array().unwrap().len(),
        1,
        "they were in a moment ago"
    );

    w.age(60 * 24 * 40).await;
    w.set("activities.visit_retention_days", w.course.campus, json!(0))
        .await;
    left.purge_visits().await.unwrap();
    assert_eq!(kept().await.as_array().unwrap().len(), 1, "zero keeps it");
    w.set("activities.visit_retention_days", w.course.campus, json!(30))
        .await;
    w.activities.purge_visits().await.unwrap();
    assert_eq!(kept().await.as_array().unwrap().len(), 1, "they still take part");
    left.purge_visits().await.unwrap();
    assert_eq!(kept().await, json!([]));
    w.drop().await;
}

#[tokio::test]
async fn the_visits_of_a_person_are_exported_and_erased_with_them() {
    let w = world().await;
    let lea = person(&w.learner);
    w.activities.visit_course(&w.learner, w.course.id).await.unwrap();
    w.activities.visit_course(&w.admin, w.course.id).await.unwrap();
    let kept = w.activities.visits_of(lea).await.unwrap();
    assert_eq!(kept["visit"].as_array().unwrap().len(), 1);
    assert_eq!(kept["last_visit"].as_array().unwrap().len(), 1);
    assert!(kept["visit"][0].get("account_id").is_none());

    let gone = w.activities.erase_visits(lea).await.unwrap();
    assert_eq!(gone, json!({ "erased": { "visit": 1, "last_visit": 1 } }));
    assert_eq!(w.activities.visits_of(lea).await.unwrap()["visit"], json!([]));
    assert_eq!(w.visits().await.len(), 1, "those of others stay");
    w.drop().await;
}
