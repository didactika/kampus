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

//! What the widgets of a campus read: who is in a course now, and what somebody has left to do in their courses.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::reports::named;
use crate::site::{Site, site};

/// The names of the people who are in a course now, as somebody reads them.
async fn online(site: &Site, session: &str, course: &str) -> Vec<String> {
    let read = format!("/activities/courses/{course}/online");
    let read = site.done(session, Method::GET, &read, None).await;
    let people = read["people"].as_array().unwrap();
    assert_eq!(read["total"].as_u64(), u64::try_from(people.len()).ok());
    people
        .iter()
        .map(|person| person["name"].as_str().unwrap().to_owned())
        .collect()
}

/// Somebody opens a course.
async fn comes_in(site: &Site, session: &str, course: &str) {
    let visit = format!("/activities/courses/{course}/visits");
    site.done(session, Method::POST, &visit, None).await;
}

#[tokio::test]
async fn who_is_in_a_course_now_is_told_to_whoever_sees_its_people_and_not_of_who_prefers_not_to() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (ana, by_ana) = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
    let (_, by_oscar) = named(&site, &admin, &course, "two@example.org", "Óscar Núñez").await;
    let (zoe, by_zoe) = named(&site, &admin, &course, "three@example.org", "Zoë Ana").await;
    let (helper, by_helper) = site.learner(&admin, "four@example.org").await;
    site.enrol(&admin, &course, &helper, "non_editing_teacher").await;
    assert_eq!(online(&site, &admin, &course).await, [""; 0]);

    for session in [&admin, &by_ana, &by_oscar, &by_zoe] {
        comes_in(&site, session, &course).await;
    }
    let all = ["Ana Pérez", "Óscar Núñez", "Zoë Ana"];
    assert_eq!(
        online(&site, &by_helper, &course).await,
        all,
        "whoever runs the campus is not one of its people"
    );
    let refused = format!("/api/v1/activities/courses/{course}/online");
    let refused = site.call(Method::GET, &refused, Some(&by_ana), &[], None).await;
    assert_eq!(
        refused.status,
        StatusCode::FORBIDDEN,
        "they do not see its people"
    );

    let apart = json!({ "activities.shown_online": false });
    let path = "/users/me/preferences";
    site.done(&by_oscar, Method::PATCH, path, Some(apart)).await;
    assert_eq!(online(&site, &admin, &course).await, ["Ana Pérez", "Zoë Ana"]);
    let visits = site.db.prefix().schema("activities");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "update {visits}.last_visit set at = now() - interval '6 minutes' where account_id = '{zoe}'"
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    assert_eq!(online(&site, &admin, &course).await, ["Ana Pérez"]);

    comes_in(&site, &by_zoe, &course).await;
    let read = format!("/courses/courses/{course}");
    let read = site.done(&admin, Method::GET, &read, None).await;
    let scope = read["scope"].as_str().unwrap();
    let every = "courses.groups.access_all";
    site.set_override(&admin, scope, "non_editing_teacher", every, "deny")
        .await;
    let mode = format!("/api/v1/settings/scopes/{scope}/courses.group_mode");
    let set = json!({ "value": "separate" });
    let set = site
        .call(
            Method::PUT,
            &mode,
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(set),
        )
        .await;
    assert!(set.status.is_success(), "{}", set.body);
    assert_eq!(
        online(&site, &by_helper, &course).await,
        [""; 0],
        "they are in no group"
    );
    let groups = format!("/courses/courses/{course}/groups");
    let group = json!({ "name": "Morning" });
    let group = site.done(&admin, Method::POST, &groups, Some(group)).await;
    let members = format!("/courses/groups/{}/members", group["id"].as_str().unwrap());
    for account in [&ana, &helper] {
        let member = json!({ "account": account });
        site.done(&admin, Method::POST, &members, Some(member)).await;
    }
    assert_eq!(online(&site, &by_helper, &course).await, ["Ana Pérez"]);
    assert_eq!(online(&site, &admin, &course).await, ["Ana Pérez", "Zoë Ana"]);
    site.drop().await;
}

/// The titles of what somebody has left to do in a course, and how many there are.
async fn left(site: &Site, session: &str, course: &str, limit: u8) -> (Vec<String>, u64) {
    let read = format!("/progress/unfinished?course={course}&limit={limit}");
    let read = site.done(session, Method::GET, &read, None).await;
    let titles = read["activities"].as_array().unwrap().iter().map(|activity| {
        assert_eq!(activity["course"], course);
        activity["title"].as_str().unwrap().to_owned()
    });
    (titles.collect(), read["total"].as_u64().unwrap())
}

#[tokio::test]
async fn what_somebody_has_left_to_do_is_what_waits_for_them_now_what_is_due_first() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (_, by_ana) = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
    let sections = format!("/courses/courses/{course}/sections");
    let sections = site.done(&admin, Method::GET, &sections, None).await;
    let place = format!(
        "/activities/sections/{}/course-modules",
        sections[0]["id"].as_str().unwrap()
    );
    let at = |days: i64| {
        let at = OffsetDateTime::now_utc() + time::Duration::days(days);
        json!(at.format(&Rfc3339).unwrap())
    };
    let add = async |title: &str, shown: &str, asks: bool, dates: Value| {
        let mut settings = json!({ "hand_in": "text" });
        for (key, value) in dates.as_object().unwrap() {
            settings[key] = value.clone();
        }
        let work = json!({
            "type": "activity_assignment", "title": title, "visibility": { "mode": shown }, "settings": settings,
        });
        let work = site.done(&admin, Method::POST, &place, Some(work)).await;
        let work = work["id"].as_str().unwrap().to_owned();
        let kinds = if asks { json!(["manual"]) } else { json!([]) };
        let rules = format!("/progress/course-modules/{work}/rules");
        site.done(&admin, Method::PUT, &rules, Some(json!({ "kinds": kinds })))
            .await;
        work
    };
    let essay = add("An essay", "shown", true, json!({})).await;
    add("It asks for nothing", "shown", false, json!({})).await;
    add("Due in a week", "shown", true, json!({ "due_at": at(7) })).await;
    add("Late already", "shown", true, json!({ "due_at": at(-2) })).await;
    add("Not open yet", "shown", true, json!({ "opens_at": at(2) })).await;
    add(
        "Closed",
        "shown",
        true,
        json!({ "due_at": at(-5), "cutoff_at": at(-3) }),
    )
    .await;
    add("Hidden", "hidden", true, json!({})).await;

    let (titles, total) = left(&site, &by_ana, &course, 10).await;
    assert_eq!(
        (titles, total),
        (
            vec![
                "Late already".to_owned(),
                "Due in a week".to_owned(),
                "An essay".to_owned()
            ],
            3
        )
    );
    let (titles, total) = left(&site, &by_ana, &course, 1).await;
    assert_eq!((titles, total), (vec!["Late already".to_owned()], 3));
    for limit in ["abc", "0", "51"] {
        let read = format!("/api/v1/progress/unfinished?course={course}&limit={limit}");
        let refused = site.call(Method::GET, &read, Some(&by_ana), &[], None).await;
        assert_eq!(
            (refused.status.as_u16(), &refused.body["code"]),
            (422, &json!("common.page_invalid")),
            "{limit}"
        );
    }
    let mark = format!("/progress/course-modules/{essay}/mark");
    site.done(&by_ana, Method::PUT, &mark, None).await;
    assert_eq!(left(&site, &by_ana, &course, 10).await.1, 2);
    assert_eq!(
        left(&site, &admin, &course, 10).await.1,
        0,
        "progress does not follow whoever runs the course"
    );
    site.drop().await;
}
