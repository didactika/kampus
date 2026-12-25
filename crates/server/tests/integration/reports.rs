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

//! The lists of the people of a course through the server: its participants and its reports, by name and a page at a
//! time, with who left and without who was deleted.

use axum::http::{Method, StatusCode, header};
use serde_json::{Value, json};

use crate::completion::run_queue;
use crate::site::{Site, site};

/// The names in a list of people.
fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|person| person["name"].as_str().unwrap())
        .collect()
}

/// A learner of a course with a name.
pub(crate) async fn named(
    site: &Site,
    admin: &str,
    course: &str,
    email: &str,
    name: &str,
) -> (String, String) {
    let (account, session) = site.learner(admin, email).await;
    let read = site
        .call(Method::GET, "/api/v1/users/me/profile", Some(&session), &[], None)
        .await;
    let version = read.headers["etag"].to_str().unwrap().to_owned();
    let saved = site
        .call(
            Method::PUT,
            "/api/v1/users/me/profile",
            Some(&session),
            &[("if-match", &version)],
            Some(json!({ "display_name": name })),
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
    site.enrol(admin, course, &account, "learner").await;
    (account, session)
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn the_people_of_a_course_and_its_reports_are_read_by_name_a_page_at_a_time() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (oscar, _) = named(&site, &admin, &course, "one@example.org", "Óscar Núñez").await;
    let (ana, by_ana) = named(&site, &admin, &course, "two@example.org", "Ana Pérez").await;
    let (zoe, by_zoe) = named(&site, &admin, &course, "three@example.org", "Zoë Ana").await;
    let sections = format!("/courses/courses/{course}/sections");
    let sections = site.done(&admin, Method::GET, &sections, None).await;
    let place = format!(
        "/activities/sections/{}/course-modules",
        sections[0]["id"].as_str().unwrap()
    );
    let page = json!({ "type": "activities.page", "title": "Read me", "settings": { "content": "x" } });
    let page = site.done(&admin, Method::POST, &place, Some(page)).await;
    let page = page["id"].as_str().unwrap();
    let progress = format!("/progress/course-modules/{page}");
    let rules = json!({ "kinds": ["manual"] });
    site.done(&admin, Method::PUT, &format!("{progress}/rules"), Some(rules))
        .await;
    let criteria = json!({ "criteria": [{ "kind": "activity", "module": page, "required": "done" }] });
    let set = format!("/progress/courses/{course}/criteria");
    site.done(&admin, Method::PUT, &set, Some(criteria)).await;
    for session in [&by_ana, &by_zoe] {
        site.done(session, Method::PUT, &format!("{progress}/mark"), None)
            .await;
    }
    let items = format!("/records/courses/{course}/records/items");
    let quiz = json!({ "title": "Quiz", "max": 10 });
    let quiz = site.done(&admin, Method::POST, &items, Some(quiz)).await;
    let grades = format!("/records/records/{}/grades", quiz["id"].as_str().unwrap());
    let grade = json!({ "grades": [{ "account": ana, "raw": 9 }, { "account": zoe, "raw": 4 }] });
    site.done(&admin, Method::PUT, &grades, Some(grade)).await;
    run_queue(&site).await;

    let people = format!("/enrol/courses/{course}/people");
    let of_grades = format!("/records/courses/{course}/grader-report");
    let of_progress = format!("/progress/courses/{course}/progress-report");
    let read = async |path: &str, query: &str| {
        site.done(&admin, Method::GET, &format!("{path}?{query}"), None)
            .await
    };
    for (path, list) in [(&people, "items"), (&of_grades, "rows"), (&of_progress, "rows")] {
        let first = read(path, "limit=2").await;
        assert_eq!(names(&first[list]), ["Ana Pérez", "Óscar Núñez"], "{first}");
        assert_eq!(first["total"], 3);
        let next = first["next"].as_str().unwrap();
        let second = read(path, &format!("limit=2&after={next}")).await;
        assert_eq!(names(&second[list]), ["Zoë Ana"], "{second}");
        assert_eq!((&second["total"], &second["next"]), (&json!(3), &Value::Null));
        let found = read(path, "search=ANA").await;
        assert_eq!(names(&found[list]), ["Ana Pérez", "Zoë Ana"], "{found}");
        assert_eq!(found["total"], 2);
        let refused = site
            .call(
                Method::GET,
                &format!("/api/v1{path}?limit=201"),
                Some(&admin),
                &[],
                None,
            )
            .await;
        assert_eq!(refused.code(), "common.page_invalid");
    }

    let everyones = format!("/progress/courses/{course}/course-progress");
    let first = read(&everyones, "limit=2").await;
    let next = first["next"].as_str().unwrap();
    let second = read(&everyones, &format!("limit=2&after={next}")).await;
    assert_eq!(second["next"], Value::Null, "{second}");
    let told: Vec<&str> = [&first, &second]
        .iter()
        .flat_map(|page| page["items"].as_array().unwrap())
        .map(|line| line["account"].as_str().unwrap())
        .collect();
    let mut everyone = vec![ana.as_str(), oscar.as_str(), zoe.as_str()];
    everyone.sort_unstable();
    assert_eq!(told, everyone, "each one once, two and then one");
    let refused = site
        .call(
            Method::GET,
            &format!("/api/v1{everyones}?after=bm90LW9uZQ"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.code(), "common.page_invalid", "a cursor of another list");

    let everyone = read(&people, "").await;
    let of_zoe = everyone["items"][2]["id"].as_str().unwrap();
    let removed = site
        .call(
            Method::DELETE,
            &format!("/api/v1/enrol/enrolments/{of_zoe}"),
            Some(&admin),
            &[("if-match", "\"1\"")],
            None,
        )
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    for path in [&of_grades, &of_progress] {
        let now = read(path, "active=true").await;
        assert_eq!(names(&now["rows"]), ["Ana Pérez", "Óscar Núñez"], "{now}");
        let left = read(path, "active=false").await;
        assert_eq!(names(&left["rows"]), ["Zoë Ana"], "{left}");
        assert_eq!(left["rows"][0]["active"], false);
        assert_eq!(left["total"], 1);
        assert_eq!(read(path, "").await["total"], 3);
    }
    let done = read(&of_progress, "completed=true&active=true").await;
    assert_eq!(names(&done["rows"]), ["Ana Pérez"], "{done}");
    assert_eq!(done["rows"][0]["state"], "completed");
    assert_eq!(done["rows"][0]["states"][0]["state"], "done");
    let rest = read(&of_progress, "completed=false").await;
    assert_eq!(names(&rest["rows"]), ["Óscar Núñez"], "{rest}");

    let identity = site.context.service::<kampus_identity::Identity>().unwrap();
    identity.erase_account(oscar.parse().unwrap()).await.unwrap();
    for (path, list, query) in [
        (&people, "items", "status=active"),
        (&of_grades, "rows", "active=true"),
        (&of_progress, "rows", "active=true"),
    ] {
        let left = read(path, query).await;
        assert_eq!(
            names(&left[list]),
            ["Ana Pérez"],
            "a deleted account is on no list"
        );
        assert_eq!(left["total"], 1);
    }
    site.drop().await;
}

#[tokio::test]
async fn the_participants_of_a_course_go_on_where_the_link_header_says() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let mut accounts = Vec::new();
    for email in ["one@example.org", "two@example.org", "three@example.org"] {
        let (account, _) = site.learner(&admin, email).await;
        site.enrol(&admin, &course, &account, "learner").await;
        accounts.push(account);
    }
    let mut path = format!("/api/v1/enrol/courses/{course}/participants?active=true&limit=2");
    let mut found = Vec::new();
    loop {
        let page = site.call(Method::GET, &path, Some(&admin), &[], None).await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        let listed = page.body.as_array().unwrap();
        found.extend(listed.iter().map(|p| p["account"].as_str().unwrap().to_owned()));
        let Some(link) = page.headers.get(header::LINK) else {
            break;
        };
        let link = link.to_str().unwrap();
        assert!(link.ends_with("; rel=\"next\""), "{link}");
        path = link[1..link.find('>').unwrap()].to_owned();
    }
    assert_eq!(found, accounts, "in the order they were enrolled");
    let refused = site
        .call(
            Method::GET,
            &format!("/api/v1/enrol/courses/{course}/participants?limit=501"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.code(), "common.page_invalid");
    let identity = site.context.service::<kampus_identity::Identity>().unwrap();
    identity
        .erase_account(accounts[0].parse().unwrap())
        .await
        .unwrap();
    let rest = format!("/enrol/courses/{course}/participants");
    let rest = site.done(&admin, Method::GET, &rest, None).await;
    assert_eq!(rest.as_array().unwrap().len(), 2, "{rest}");
    site.drop().await;
}

#[tokio::test]
async fn a_course_counts_its_people_by_status_and_way_in_and_names_those_of_its_groups() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (ana, _) = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
    let (oscar, _) = named(&site, &admin, &course, "two@example.org", "Óscar Núñez").await;
    let groups = format!("/courses/courses/{course}/groups");
    let lab = site
        .done(&admin, Method::POST, &groups, Some(json!({ "name": "Lab A" })))
        .await;
    let members = format!("/courses/groups/{}/members", lab["id"].as_str().unwrap());
    for account in [&ana, &oscar] {
        let member = json!({ "account": account });
        site.done(&admin, Method::POST, &members, Some(member)).await;
    }
    let read = async |path: String| site.done(&admin, Method::GET, &path, None).await;
    let people = format!("/enrol/courses/{course}/people");
    let ways = format!("/enrol/courses/{course}/enrolment-instances");
    let enrolled = async || {
        let ways = read(ways.clone()).await;
        let ways = ways.as_array().unwrap().iter();
        ways.map(|way| way["enrolments"].as_u64().unwrap()).sum::<u64>()
    };

    let everyone = read(people.clone()).await;
    let of_oscar = everyone["items"][1]["id"].as_str().unwrap();
    let suspended = site
        .call(
            Method::PUT,
            &format!("/api/v1/enrol/enrolments/{of_oscar}"),
            Some(&admin),
            &[("if-match", "\"1\"")],
            Some(json!({ "status": "suspended" })),
        )
        .await;
    assert_eq!(suspended.status, StatusCode::OK, "{}", suspended.body);
    for (query, expected) in [
        ("status=active", &["Ana Pérez"][..]),
        ("status=suspended", &["Óscar Núñez"][..]),
        ("status=suspended&search=ana", &[][..]),
    ] {
        let found = read(format!("{people}?{query}")).await;
        assert_eq!(names(&found["items"]), expected, "{query}: {found}");
        assert_eq!(found["total"], expected.len());
        assert_eq!(found["people"], 2, "whatever the filter");
    }
    assert_eq!(names(&read(members.clone()).await), ["Ana Pérez", "Óscar Núñez"]);
    assert_eq!(enrolled().await, 2);

    let identity = site.context.service::<kampus_identity::Identity>().unwrap();
    identity.erase_account(ana.parse().unwrap()).await.unwrap();
    assert_eq!(names(&read(members.clone()).await), ["Óscar Núñez"]);
    assert_eq!(enrolled().await, 1, "a deleted account counts nowhere");
    assert_eq!(read(people).await["people"], 1);
    site.drop().await;
}
