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
// @package   kampus-server
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Course progress through the API: a teacher says what a course requires, the job evaluates the people the
//! course follows, a completion is recorded and revoked when a criterion stops being met, and a teacher of
//! the role a criterion names approves.

use axum::http::{Method, StatusCode};
use kampus_progress::Progress;
use serde_json::{Value, json};

use crate::site::{Site, site};

/// Delivers the events to their listeners, then runs the queue of course progress until both are empty.
pub(crate) async fn run_queue(site: &Site) {
    let progress = site.context.service::<Progress>().unwrap();
    loop {
        site.deliver_events().await;
        if progress.recalculate_courses().await.unwrap() == 0 {
            break;
        }
    }
}

/// The course progress of the caller.
async fn mine(site: &Site, who: &str, course: &str) -> Value {
    let answer = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/my-course-progress"),
            Some(who),
            &[],
            None,
        )
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    answer.body
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one session read from top to bottom")]
async fn a_learner_completes_a_course_by_its_criteria_and_loses_it_when_one_stops_holding() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let instance = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
            Some(&admin),
            &[],
            Some(json!({ "method": "self", "name": "Self", "role": site.roles["learner"] })),
        )
        .await;
    let instance = instance.body["id"].as_str().unwrap().to_owned();
    site.call(
        Method::POST,
        &format!("/api/v1/enrol/enrolment-instances/{instance}/self"),
        Some(&lea),
        &[],
        Some(json!({})),
    )
    .await;
    let sections = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}/sections"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let section = sections.body[0]["id"].as_str().unwrap().to_owned();
    let page = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&admin),
            &[],
            Some(json!({ "type": "activities.page", "title": "Read me", "settings": { "content": "x" } })),
        )
        .await;
    let page = page.body["id"].as_str().unwrap().to_owned();
    site.call(
        Method::PUT,
        &format!("/api/v1/progress/course-modules/{page}/rules"),
        Some(&admin),
        &[],
        Some(json!({ "kinds": ["view"] })),
    )
    .await;
    let record = site
        .call(
            Method::POST,
            &format!("/api/v1/records/courses/{course}/records/items"),
            Some(&admin),
            &[],
            Some(json!({ "title": "Exam", "max": 10 })),
        )
        .await;
    let record = record.body["id"].as_str().unwrap().to_owned();
    let criteria = format!("/api/v1/progress/courses/{course}/criteria");
    let defined = site
        .call(
            Method::PUT,
            &criteria,
            Some(&admin),
            &[],
            Some(json!({ "aggregation": "all", "criteria": [
                { "kind": "activity", "module": page, "required": "done" },
                { "kind": "grade", "record": record, "min_percent": 50 },
                { "kind": "role_approval", "role": site.roles["teacher"] },
                { "kind": "date", "on_or_after": "2000-01-01T00:00:00Z" }
            ] })),
        )
        .await;
    assert_eq!(defined.status, StatusCode::OK, "{}", defined.body);
    assert_eq!(defined.body["criteria"].as_array().unwrap().len(), 4);
    let denied = site
        .call(
            Method::PUT,
            &criteria,
            Some(&lea),
            &[],
            Some(json!({ "criteria": [] })),
        )
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    let itself = site
        .call(
            Method::PUT,
            &criteria,
            Some(&admin),
            &[],
            Some(json!({ "criteria": [{ "kind": "course", "course": course }] })),
        )
        .await;
    assert_eq!(itself.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", itself.body);

    run_queue(&site).await;
    let before = mine(&site, &lea, &course).await;
    assert_eq!(before["state"], "in_progress", "{before}");
    assert_eq!(before["criteria"][3]["met"], true, "the date has passed");

    site.call(
        Method::POST,
        &format!("/api/v1/progress/course-modules/{page}/views"),
        Some(&lea),
        &[],
        None,
    )
    .await;
    site.call(
        Method::PUT,
        &format!("/api/v1/records/records/{record}/grades"),
        Some(&admin),
        &[],
        Some(json!({ "grades": [{ "account": lea_id, "raw": 8 }] })),
    )
    .await;
    let approval = before["criteria"][2]["id"].as_str().unwrap().to_owned();
    let not_a_teacher = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/criteria/{approval}/approvals/{lea_id}"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(
        not_a_teacher.status,
        StatusCode::FORBIDDEN,
        "{}",
        not_a_teacher.body
    );
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let admin_id = me.body["id"].as_str().unwrap().to_owned();
    site.enrol(&admin, &course, &admin_id, "teacher").await;
    let approved = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/criteria/{approval}/approvals/{lea_id}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(approved.status, StatusCode::NO_CONTENT, "{}", approved.body);
    run_queue(&site).await;
    let done = mine(&site, &lea, &course).await;
    assert_eq!(done["state"], "completed", "{done}");
    assert!(done["completed_at"].is_string());
    site.deliver_events().await;
    let inbox = site
        .call(Method::GET, "/api/v1/notify/inbox", Some(&lea), &[], None)
        .await;
    assert!(
        inbox.body.to_string().contains("progress.course_completed"),
        "{}",
        inbox.body
    );

    let hidden = format!("/api/v1/records/records/{record}/grades/{lea_id}/hidden");
    let hid = site
        .call(
            Method::PUT,
            &hidden,
            Some(&admin),
            &[],
            Some(json!({ "until": "2999-12-31T00:00:00Z" })),
        )
        .await;
    assert!(hid.status.is_success(), "{}", hid.body);
    let unseen = mine(&site, &lea, &course).await;
    let by_grade = unseen["criteria"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == "grade")
        .unwrap();
    assert_eq!(
        by_grade["hidden"], true,
        "a hidden grade decides nothing the learner reads: {unseen}"
    );
    assert_eq!(by_grade["met"], false, "{unseen}");
    site.call(Method::DELETE, &hidden, Some(&admin), &[], None).await;
    let seen = mine(&site, &lea, &course).await;
    assert!(
        seen["criteria"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["hidden"] == false),
        "shown again: {seen}"
    );
    for (who, expected) in [
        (
            &admin,
            json!({ "view_all": true, "decide": true, "manage": true }),
        ),
        (
            &lea,
            json!({ "view_all": false, "decide": false, "manage": false, "mark": true }),
        ),
    ] {
        let abilities = site
            .call(
                Method::GET,
                &format!("/api/v1/progress/courses/{course}/abilities"),
                Some(who),
                &[],
                None,
            )
            .await;
        assert_eq!(abilities.status, StatusCode::OK, "{}", abilities.body);
        for (key, value) in expected.as_object().unwrap() {
            assert_eq!(&abilities.body[key], value, "{key}: {}", abilities.body);
        }
    }
    let marks = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/my-marks"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(marks.status, StatusCode::OK, "{}", marks.body);
    assert!(
        marks.body.as_array().unwrap().is_empty(),
        "no course module asks to be marked: {}",
        marks.body
    );
    let manual = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&admin),
            &[],
            Some(json!({ "type": "activities.page", "title": "Mark me", "settings": { "content": "x" } })),
        )
        .await;
    let manual = manual.body["id"].as_str().unwrap().to_owned();
    site.call(
        Method::PUT,
        &format!("/api/v1/progress/course-modules/{manual}/rules"),
        Some(&admin),
        &[],
        Some(json!({ "kinds": ["manual"] })),
    )
    .await;
    let own_marks = async || {
        site.call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/my-marks"),
            Some(&lea),
            &[],
            None,
        )
        .await
        .body
    };
    assert_eq!(
        own_marks().await,
        json!([{ "course_module": manual, "marked": false }]),
        "the course module that asks to be marked is offered"
    );
    let marked = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/course-modules/{manual}/mark"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert!(marked.status.is_success(), "{}", marked.body);
    assert_eq!(
        own_marks().await,
        json!([{ "course_module": manual, "marked": true }]),
        "and read as marked once marked"
    );

    let report = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/course-progress"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(report.status, StatusCode::OK, "{}", report.body);
    assert_eq!(
        report.body["items"].as_array().unwrap().len(),
        1,
        "only who the course follows: {}",
        report.body
    );
    assert_eq!(report.body["next"], json!(null));
    let paged = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/progress-report?limit=1"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(paged.status, StatusCode::OK, "{}", paged.body);
    let rows = paged.body["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{}", paged.body);
    assert_eq!(rows[0]["account"], lea_id.as_str());
    assert_eq!(rows[0]["state"], "completed", "{}", paged.body);
    assert!(
        rows[0]["states"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["course_module"] == page.as_str()),
        "the states of the person come with the report: {}",
        paged.body
    );
    assert!(paged.body["next"].is_null(), "one person, one page");
    let rules = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/rules"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(rules.status, StatusCode::OK, "{}", rules.body);
    assert!(
        rules
            .body
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["course_module"] == page.as_str() && !r["kinds"].as_array().unwrap().is_empty()),
        "the rules of the course modules come together: {}",
        rules.body
    );
    let refused = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{course}/progress-report"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);

    site.call(
        Method::PUT,
        &format!("/api/v1/records/records/{record}/grades"),
        Some(&admin),
        &[],
        Some(json!({ "grades": [{ "account": lea_id, "raw": 2 }] })),
    )
    .await;
    run_queue(&site).await;
    assert_eq!(
        mine(&site, &lea, &course).await["state"],
        "in_progress",
        "revoked when the grade no longer holds"
    );

    let kept = defined.body["criteria"].clone();
    let mut criteria_final = json!({ "aggregation": "all", "final": true, "criteria": kept });
    criteria_final["criteria"].as_array_mut().unwrap().remove(1);
    let redefined = site
        .call(Method::PUT, &criteria, Some(&admin), &[], Some(criteria_final))
        .await;
    assert_eq!(redefined.status, StatusCode::OK, "{}", redefined.body);
    run_queue(&site).await;
    let again = mine(&site, &lea, &course).await;
    assert_eq!(
        again["state"], "completed",
        "the approval stayed with its criterion: {again}"
    );
    site.drop().await;
}

/// A self enrolment instance of a course for learners; returns its id.
async fn self_instance(site: &Site, admin: &str, course: &str) -> String {
    let instance = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
            Some(admin),
            &[],
            Some(json!({ "method": "self", "name": "Self", "role": site.roles["learner"] })),
        )
        .await;
    assert_eq!(instance.status, StatusCode::CREATED, "{}", instance.body);
    instance.body["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one session read from top to bottom")]
async fn a_learner_enrols_in_a_course_only_after_completing_the_one_it_requires() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (category, first) = site.open_course(&admin).await;
    let second = site
        .call(
            Method::POST,
            &format!("/api/v1/courses/categories/{category}/courses"),
            Some(&admin),
            &[],
            Some(json!({ "short_name": "PHY102", "full_name": "Physics II" })),
        )
        .await;
    let second = second.body["id"].as_str().unwrap().to_owned();
    site.publish(&admin, &second).await;
    let (_, lea) = site.learner(&admin, "lea@example.org").await;

    let set = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/courses/{second}/prerequisites"),
            Some(&admin),
            &[],
            Some(json!({ "requires": [first] })),
        )
        .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    assert_eq!(set.body["requires"][0], first.as_str());
    let around = site
        .call(
            Method::GET,
            &format!("/api/v1/progress/courses/{first}/prerequisites"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(around.body["required_by"][0], second.as_str());
    let cycle = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/courses/{first}/prerequisites"),
            Some(&admin),
            &[],
            Some(json!({ "requires": [second] })),
        )
        .await;
    assert_eq!(cycle.status, StatusCode::CONFLICT, "{}", cycle.body);
    assert_eq!(cycle.code(), "progress.prerequisites_cycle");
    let through_criteria = site
        .call(
            Method::PUT,
            &format!("/api/v1/progress/courses/{first}/criteria"),
            Some(&admin),
            &[],
            Some(json!({ "criteria": [{ "kind": "course", "course": second }] })),
        )
        .await;
    assert_eq!(through_criteria.code(), "progress.criteria_cycle");

    let join_second = format!(
        "/api/v1/enrol/enrolment-instances/{}/self",
        self_instance(&site, &admin, &second).await
    );
    let refused = site
        .call(Method::POST, &join_second, Some(&lea), &[], Some(json!({})))
        .await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.body);
    assert_eq!(refused.code(), "enrol.prerequisites_missing");

    site.call(
        Method::PUT,
        &format!("/api/v1/progress/courses/{first}/criteria"),
        Some(&admin),
        &[],
        Some(json!({ "criteria": [{ "kind": "date", "on_or_after": "2000-01-01T00:00:00Z" }] })),
    )
    .await;
    let join_first = format!(
        "/api/v1/enrol/enrolment-instances/{}/self",
        self_instance(&site, &admin, &first).await
    );
    let joined = site
        .call(Method::POST, &join_first, Some(&lea), &[], Some(json!({})))
        .await;
    assert_eq!(joined.status, StatusCode::CREATED, "{}", joined.body);
    let progress = site.context.service::<Progress>().unwrap();
    progress.queue_timed().await.unwrap();
    run_queue(&site).await;
    assert_eq!(mine(&site, &lea, &first).await["state"], "completed");

    let accepted = site
        .call(Method::POST, &join_second, Some(&lea), &[], Some(json!({})))
        .await;
    assert_eq!(accepted.status, StatusCode::CREATED, "{}", accepted.body);
    site.drop().await;
}

#[tokio::test]
async fn a_course_can_keep_its_people_from_being_told_about_their_progress() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let join = format!(
        "/api/v1/enrol/enrolment-instances/{}/self",
        self_instance(&site, &admin, &course).await
    );
    site.call(Method::POST, &join, Some(&lea), &[], Some(json!({})))
        .await;
    site.call(
        Method::PUT,
        &format!("/api/v1/progress/courses/{course}/criteria"),
        Some(&admin),
        &[],
        Some(json!({ "criteria": [{ "kind": "date", "on_or_after": "2000-01-01T00:00:00Z" }] })),
    )
    .await;
    let found = site
        .call(
            Method::GET,
            &format!("/api/v1/courses/courses/{course}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let scope: kampus_access::ScopeId = serde_json::from_value(found.body["scope"].clone()).unwrap();
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let admin_id: kampus_access::PrincipalId = serde_json::from_value(me.body["id"].clone()).unwrap();
    site.context
        .service::<kampus_settings::Settings>()
        .unwrap()
        .set(
            &kampus_access::Actor::Principal(admin_id),
            "progress.notify",
            scope,
            json!(false),
            false,
            None,
        )
        .await
        .unwrap();
    run_queue(&site).await;
    assert_eq!(mine(&site, &lea, &course).await["state"], "completed");
    site.deliver_events().await;
    let inbox = site
        .call(Method::GET, "/api/v1/notify/inbox", Some(&lea), &[], None)
        .await;
    assert!(
        !inbox.body.to_string().contains("progress.course_completed"),
        "{}",
        inbox.body
    );
    site.drop().await;
}

#[tokio::test]
async fn a_role_that_approves_a_course_or_enrols_in_it_is_not_deleted() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let role = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{}/roles", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "short_name": "tutor", "template": "teacher", "kinds": ["course"] })),
        )
        .await;
    let role = role.body["id"].as_str().unwrap().to_owned();
    let delete = || {
        let (site, admin, path) = (&site, &admin, format!("/api/v1/access/roles/{role}"));
        async move {
            site.call(Method::DELETE, &path, Some(admin), &[("if-match", "\"1\"")], None)
                .await
        }
    };
    let criteria = format!("/api/v1/progress/courses/{course}/criteria");
    let approves = json!({ "criteria": [{ "kind": "role_approval", "role": role }] });
    let defined = site
        .call(Method::PUT, &criteria, Some(&admin), &[], Some(approves))
        .await;
    assert_eq!(defined.status, StatusCode::OK, "{}", defined.body);
    let used = delete().await;
    assert_eq!(
        (used.status, used.code(), &used.body["params"]["module"]),
        (StatusCode::CONFLICT, "access.role_in_use", &json!("progress"))
    );
    site.call(
        Method::PUT,
        &criteria,
        Some(&admin),
        &[],
        Some(json!({ "criteria": [] })),
    )
    .await;
    let way = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
            Some(&admin),
            &[],
            Some(json!({ "method": "self", "name": "Tutors", "role": role })),
        )
        .await;
    assert_eq!(way.status, StatusCode::CREATED, "{}", way.body);
    let used = delete().await;
    assert_eq!(
        (used.code(), &used.body["params"]["module"]),
        ("access.role_in_use", &json!("enrol"))
    );
    site.drop().await;
}
