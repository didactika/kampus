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

//! Page templates through the server: a campus gives a home to the members of a course group, of the groups of a
//! group set and of a system group, which customisation reaches through the adapter the server binds.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::site::{Site, site};

/// The password of the people these tests make.
const THEIR_PASSWORD: &str = "a-long-enough-password-1";

/// The home of the site.
const HOME: &str = "customise.dashboard";

/// Makes an active person, signs them in once, and answers the id and the scope of the account.
async fn person(site: &Site, admin: &str, username: &str) -> (String, String) {
    let made = site
        .call(
            Method::POST,
            &format!("/api/v1/identity/campuses/{}/accounts", site.campus),
            Some(admin),
            &[],
            Some(json!({ "email": format!("{username}@example.org"), "username": username, "password": THEIR_PASSWORD })),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let session = signed_in(site, username).await;
    let me = expect(
        site,
        &session,
        (Method::GET, "/api/v1/identity/me"),
        None,
        StatusCode::OK,
    )
    .await;
    (
        made.body["id"].as_str().unwrap().to_owned(),
        me["scope"].as_str().unwrap().to_owned(),
    )
}

/// Signs a person in and answers the session.
async fn signed_in(site: &Site, username: &str) -> String {
    let answer = site
        .call(
            Method::POST,
            "/api/v1/identity/auth/sign-in",
            None,
            &[],
            Some(json!({ "name": username, "password": THEIR_PASSWORD })),
        )
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    answer.session()
}

/// Sends a request that must answer a status, and answers its body.
async fn expect(
    site: &Site,
    session: &str,
    (method, uri): (Method, &str),
    body: Option<Value>,
    status: StatusCode,
) -> Value {
    let answer = site.call(method, uri, Some(session), &[], body).await;
    assert_eq!(answer.status, status, "{uri}: {}", answer.body);
    answer.body
}

/// The people of these tests, each as an account and its scope (Ana in the group Red, Ben in a group of the set
/// Labs, Cai in the system group Staff, Dan in none), and the group, the set and the system group.
struct Groups {
    /// Ana, Ben, Cai and Dan.
    people: Vec<(String, String)>,
    /// The group Red.
    red: String,
    /// The set Labs.
    set: String,
    /// The system group Staff.
    staff: String,
}

/// Makes the people, the course groups, the group set and the system group of these tests.
async fn groups(site: &Site, admin: &str) -> Groups {
    let (_, course) = site.course(admin).await;
    let mut people = Vec::new();
    for name in ["ana", "ben", "cai", "dan"] {
        people.push(person(site, admin, name).await);
    }
    for (account, _) in &people[..2] {
        site.enrol(admin, &course, account, "learner").await;
    }
    let groups = format!("/api/v1/courses/courses/{course}/groups");
    let mut made = Vec::new();
    for name in ["Red", "Blue"] {
        let group = expect(
            site,
            admin,
            (Method::POST, &groups),
            Some(json!({ "name": name })),
            StatusCode::CREATED,
        )
        .await;
        made.push(group["id"].as_str().unwrap().to_owned());
    }
    for (group, (account, _)) in made.iter().zip(&people) {
        expect(
            site,
            admin,
            (Method::POST, &format!("/api/v1/courses/groups/{group}/members")),
            Some(json!({ "account": account })),
            StatusCode::NO_CONTENT,
        )
        .await;
    }
    let set = expect(
        site,
        admin,
        (
            Method::POST,
            &format!("/api/v1/courses/courses/{course}/group-sets"),
        ),
        Some(json!({ "name": "Labs" })),
        StatusCode::CREATED,
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    expect(
        site,
        admin,
        (
            Method::PUT,
            &format!("/api/v1/courses/group-sets/{set}/groups/{}", made[1]),
        ),
        None,
        StatusCode::NO_CONTENT,
    )
    .await;
    let staff = expect(
        site,
        admin,
        (
            Method::POST,
            &format!("/api/v1/users/scopes/{}/system-groups", site.campus),
        ),
        Some(json!({ "code": "staff", "name": "Staff" })),
        StatusCode::CREATED,
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    expect(
        site,
        admin,
        (
            Method::PUT,
            &format!("/api/v1/users/system-groups/{staff}/members/{}", people[2].0),
        ),
        None,
        StatusCode::NO_CONTENT,
    )
    .await;
    Groups {
        people,
        red: made[0].clone(),
        set,
        staff,
    }
}

/// Counts what a template reaches, applies it, lists it and deletes it.
async fn counted_applied_and_deleted(site: &Site, admin: &str, template: &str) {
    let reach = expect(
        site,
        admin,
        (
            Method::GET,
            &format!("/api/v1/customise/templates/{template}/reach"),
        ),
        None,
        StatusCode::OK,
    )
    .await;
    assert_eq!(reach, json!({ "reached": 3, "own": 0 }));
    let applied = expect(
        site,
        admin,
        (
            Method::POST,
            &format!("/api/v1/customise/templates/{template}/apply"),
        ),
        None,
        StatusCode::ACCEPTED,
    )
    .await;
    assert!(applied["job"].is_string(), "{applied}");
    let listed = expect(
        site,
        admin,
        (
            Method::GET,
            &format!(
                "/api/v1/customise/scopes/{}/templates?page_kind={HOME}",
                site.campus
            ),
        ),
        None,
        StatusCode::OK,
    )
    .await;
    assert_eq!(listed["items"][0]["labels"]["es"], "Grupos");
    expect(
        site,
        admin,
        (Method::DELETE, &format!("/api/v1/customise/templates/{template}")),
        None,
        StatusCode::NO_CONTENT,
    )
    .await;
}

#[tokio::test]
async fn a_home_template_reaches_course_groups_group_sets_and_system_groups() {
    let site = site().await;
    let admin = site.session("admin").await;
    let Groups {
        people,
        red,
        set,
        staff,
    } = groups(&site, &admin).await;

    let template = expect(
        &site,
        &admin,
        (
            Method::POST,
            &format!("/api/v1/customise/scopes/{}/templates", site.campus),
        ),
        Some(json!({ "page_kind": HOME, "code": "groups", "labels": { "en": "Groups", "es": "Grupos" } })),
        StatusCode::CREATED,
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let given = expect(
        &site,
        &admin,
        (
            Method::PUT,
            &format!("/api/v1/customise/templates/{template}/audiences"),
        ),
        Some(json!({ "groups": [red], "group_sets": [set], "system_groups": [staff] })),
        StatusCode::OK,
    )
    .await;
    assert_eq!(given["audiences"]["groups"][0]["label"], "Red", "{given}");
    assert_eq!(given["audiences"]["groups"][0]["detail"], "PHY101");
    assert_eq!(given["audiences"]["group_sets"][0]["label"], "Labs");
    assert_eq!(given["audiences"]["system_groups"][0]["label"], "Staff");

    for (at, name) in ["ana", "ben", "cai", "dan"].into_iter().enumerate() {
        let session = signed_in(&site, name).await;
        let home = expect(
            &site,
            &session,
            (
                Method::GET,
                &format!("/api/v1/customise/scopes/{}/layouts/{HOME}", people[at].1),
            ),
            None,
            StatusCode::OK,
        )
        .await;
        let reached = home["origin"]["from"] == "template" && home["origin"]["template"] == template.as_str();
        assert_eq!(reached, name != "dan", "{name}: {home}");
    }
    let dan = signed_in(&site, "dan").await;
    expect(
        &site,
        &dan,
        (
            Method::GET,
            &format!("/api/v1/customise/scopes/{}/layouts/{HOME}", people[0].1),
        ),
        None,
        StatusCode::FORBIDDEN,
    )
    .await;
    let preview = expect(
        &site,
        &admin,
        (
            Method::GET,
            &format!(
                "/api/v1/customise/scopes/{}/layouts/{HOME}?for={}",
                people[0].1, people[0].0
            ),
        ),
        None,
        StatusCode::OK,
    )
    .await;
    assert_eq!(preview["origin"]["from"], "template");
    assert_eq!(preview["editable"], false);

    counted_applied_and_deleted(&site, &admin, &template).await;
    site.drop().await;
}
