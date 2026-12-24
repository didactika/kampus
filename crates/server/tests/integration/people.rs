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

//! What whoever administers the people of a campus does with someone else's account: reads and ends their
//! sessions, reads the tokens of a service account, finds accounts by id, lists the system groups of the campus
//! and takes a picture away. And whom the lists of people show: those who hold a role with their names, and never a
//! deleted account.

use axum::http::{Method, StatusCode};
use kampus_identity::Identity;
use kampus_module::PrivacyRun;
use kampus_server::wiring::registry::MODULES;
use serde_json::json;

use crate::site::{Site, site};

/// The password of the people these tests make.
const THEIR_PASSWORD: &str = "a-long-enough-password-1";

/// Makes an active person with [`THEIR_PASSWORD`] and answers the id of the account.
async fn person(site: &Site, admin: &str, username: &str) -> String {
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
    made.body["id"].as_str().unwrap().to_owned()
}

/// Signs a person in with [`THEIR_PASSWORD`] and answers the session.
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

#[tokio::test]
async fn the_sessions_of_a_person_are_read_and_ended_by_whoever_administers_them() {
    let site = site().await;
    let admin = site.session("admin").await;
    let lin = person(&site, &admin, "lin").await;
    let phone = signed_in(&site, "lin").await;
    let laptop = signed_in(&site, "lin").await;
    let sessions = format!("/api/v1/identity/accounts/{lin}/sessions");

    let read = site.call(Method::GET, &sessions, Some(&admin), &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    let open = read.body.as_array().unwrap().clone();
    assert_eq!(open.len(), 2, "{}", read.body);
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let theirs = format!(
        "/api/v1/identity/accounts/{}/sessions",
        me.body["id"].as_str().unwrap()
    );
    let refused = site.call(Method::GET, &theirs, Some(&phone), &[], None).await;
    assert_eq!(
        refused.status,
        StatusCode::FORBIDDEN,
        "a person does not read the sessions of others"
    );

    let newest = open[0]["id"].as_str().unwrap();
    let ended = site
        .call(
            Method::DELETE,
            &format!("{sessions}/{newest}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT, "{}", ended.body);
    let read = site.call(Method::GET, &sessions, Some(&admin), &[], None).await;
    assert_eq!(read.body.as_array().unwrap().len(), 1);

    let everywhere = site
        .call(Method::DELETE, &sessions, Some(&admin), &[], None)
        .await;
    assert_eq!(everywhere.body["ended"], 1, "{}", everywhere.body);
    for session in [&phone, &laptop] {
        let gone = site
            .call(Method::GET, "/api/v1/identity/me", Some(session), &[], None)
            .await;
        assert_eq!(gone.status, StatusCode::UNAUTHORIZED, "signed out everywhere");
    }
    site.drop().await;
}

#[tokio::test]
async fn the_tokens_of_a_service_account_are_listed_without_their_secret() {
    let site = site().await;
    let admin = site.session("admin").await;
    let made = site
        .call(
            Method::POST,
            &format!("/api/v1/identity/campuses/{}/service-accounts", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "username": "reports" })),
        )
        .await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    let service = made.body["id"].as_str().unwrap().to_owned();
    // A token carries only what its account holds, so the service account is given a role first.
    let granted = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{}/grants", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "role": site.roles["manager"].to_string(), "principal": service })),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.body);
    let tokens = format!("/api/v1/identity/accounts/{service}/tokens");
    let issued = site
        .call(
            Method::POST,
            &tokens,
            Some(&admin),
            &[],
            Some(json!({ "name": "nightly", "scopes": [{ "permission": "identity.account.read", "scope": site.campus.to_string() }] })),
        )
        .await;
    assert_eq!(issued.status, StatusCode::CREATED, "{}", issued.body);
    let secret = issued.body["token"].as_str().unwrap().to_owned();

    let read = site.call(Method::GET, &tokens, Some(&admin), &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(read.body[0]["name"], "nightly");
    assert_eq!(read.body[0]["scopes"][0]["permission"], "identity.account.read");
    assert!(
        !read.body.to_string().contains(&secret),
        "the secret is shown only once"
    );
    site.drop().await;
}

#[tokio::test]
async fn accounts_are_found_by_their_ids_up_to_two_hundred() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ada = person(&site, &admin, "ada").await;
    let _grace = person(&site, &admin, "grace").await;
    let alan = person(&site, &admin, "alan").await;
    let list = format!("/api/v1/identity/campuses/{}/accounts", site.campus);
    let found = site
        .call(
            Method::GET,
            &format!("{list}?ids={ada},{alan}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.body);
    let mut names: Vec<&str> = found.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["username"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["ada", "alan"]);
    let many = vec![ada.as_str(); 201].join(",");
    let refused = site
        .call(
            Method::GET,
            &format!("{list}?ids={many}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(
        refused.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        refused.body
    );
    site.drop().await;
}

#[tokio::test]
async fn the_system_groups_of_a_campus_are_listed_by_name_with_their_people() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ada = person(&site, &admin, "ada").await;
    let groups = format!("/api/v1/users/scopes/{}/system-groups", site.campus);
    for (code, name) in [("staff", "Staff"), ("alumni", "Alumni")] {
        let made = site
            .call(
                Method::POST,
                &groups,
                Some(&admin),
                &[],
                Some(json!({ "code": code, "name": name })),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        if code == "staff" {
            let id = made.body["id"].as_str().unwrap();
            let added = site
                .call(
                    Method::PUT,
                    &format!("/api/v1/users/system-groups/{id}/members/{ada}"),
                    Some(&admin),
                    &[],
                    None,
                )
                .await;
            assert_eq!(added.status, StatusCode::NO_CONTENT, "{}", added.body);
        }
    }
    let read = site.call(Method::GET, &groups, Some(&admin), &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    let listed: Vec<(String, u64)> = read
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            (
                g["name"].as_str().unwrap().to_owned(),
                g["members"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, [("Alumni".to_owned(), 0), ("Staff".to_owned(), 1)]);
    let refused = site
        .call(
            Method::GET,
            &groups,
            Some(&signed_in(&site, "ada").await),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn a_system_group_is_deleted_unless_a_course_takes_its_people_from_it() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ada = person(&site, &admin, "ada").await;
    let groups = format!("/api/v1/users/scopes/{}/system-groups", site.campus);
    let mut made = Vec::new();
    for code in ["staff", "alumni"] {
        let group = json!({ "code": code, "name": code });
        let answer = site
            .call(Method::POST, &groups, Some(&admin), &[], Some(group))
            .await;
        made.push(answer.body["id"].as_str().unwrap().to_owned());
    }
    let member = format!("/api/v1/users/system-groups/{}/members/{ada}", made[0]);
    site.call(Method::PUT, &member, Some(&admin), &[], None).await;
    let (_, course) = site.course(&admin).await;
    let method = json!({ "method": "system_group", "name": "Alumni", "role": site.roles["learner"], "source": made[1] });
    let linked = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
            Some(&admin),
            &[],
            Some(method),
        )
        .await;
    assert_eq!(linked.status, StatusCode::CREATED, "{}", linked.body);

    let staff = format!("/api/v1/users/system-groups/{}", made[0]);
    let refused = site
        .call(
            Method::DELETE,
            &staff,
            Some(&signed_in(&site, "ada").await),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let deleted = site.call(Method::DELETE, &staff, Some(&admin), &[], None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.body);
    let again = site.call(Method::DELETE, &staff, Some(&admin), &[], None).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
    let alumni = format!("/api/v1/users/system-groups/{}", made[1]);
    let used = site.call(Method::DELETE, &alumni, Some(&admin), &[], None).await;
    assert_eq!(used.status, StatusCode::CONFLICT, "{}", used.body);
    assert_eq!(used.body["code"], "users.group_in_use");
    site.drop().await;
}

#[tokio::test]
async fn a_picture_is_taken_away_only_by_whoever_may_change_the_profiles_of_others() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ada = person(&site, &admin, "ada").await;
    let picture = format!("/api/v1/users/accounts/{ada}/picture");
    let none = site.call(Method::DELETE, &picture, Some(&admin), &[], None).await;
    assert_eq!(none.status, StatusCode::NOT_FOUND, "{}", none.body);
    assert_eq!(none.body["code"], "users.picture_not_found");
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let theirs = format!(
        "/api/v1/users/accounts/{}/picture",
        me.body["id"].as_str().unwrap()
    );
    let refused = site
        .call(
            Method::DELETE,
            &theirs,
            Some(&signed_in(&site, "ada").await),
            &[],
            None,
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);
    site.drop().await;
}

/// Erases a person as the end of the days a deletion waits does: what every module keeps, then the account.
async fn erased(site: &Site, account: &str) {
    for handler in MODULES.iter().flat_map(|m| m.privacy_handlers) {
        (handler.erase)(PrivacyRun {
            category: handler.code,
            account: account.parse().unwrap(),
            services: &site.context,
            purge: false,
        })
        .await
        .unwrap();
    }
    let identity = site.context.service::<Identity>().unwrap();
    identity.erase_account(account.parse().unwrap()).await.unwrap();
}

/// The accounts a list answers, by the id each row has in a field.
async fn listed(site: &Site, admin: &str, path: &str, field: &str) -> Vec<String> {
    let read = site.call(Method::GET, path, Some(admin), &[], None).await;
    assert_eq!(read.status, StatusCode::OK, "{path}: {}", read.body);
    let rows = read.body.get("items").unwrap_or(&read.body).as_array().unwrap();
    rows.iter()
        .map(|row| row[field].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_deleted_account_is_in_no_list_of_people_but_that_of_the_deleted_ones() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus;
    let (_, course) = site.course(&admin).await;
    let lin = person(&site, &admin, "park.lin").await;
    let ada = person(&site, &admin, "park.ada").await;
    let manager = site.roles["manager"].to_string();
    let mut groups = Vec::new();
    for (path, body) in [
        (
            format!("/api/v1/users/scopes/{campus}/system-groups"),
            json!({ "code": "staff", "name": "Staff" }),
        ),
        (
            format!("/api/v1/courses/courses/{course}/groups"),
            json!({ "name": "Seminar" }),
        ),
    ] {
        let made = site
            .call(Method::POST, &path, Some(&admin), &[], Some(body))
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        groups.push(made.body["id"].as_str().unwrap().to_owned());
    }
    let of_campus = format!("/api/v1/users/system-groups/{}/members", groups[0]);
    let of_course = format!("/api/v1/courses/groups/{}/members", groups[1]);
    for account in [&lin, &ada] {
        site.enrol(&admin, &course, account, "learner").await;
        let granted = site
            .call(
                Method::POST,
                &format!("/api/v1/access/scopes/{campus}/grants"),
                Some(&admin),
                &[],
                Some(json!({ "role": manager, "principal": account })),
            )
            .await;
        assert!(granted.status.is_success(), "{}", granted.body);
        let joined = site
            .call(
                Method::PUT,
                &format!("{of_campus}/{account}"),
                Some(&admin),
                &[],
                None,
            )
            .await;
        assert!(joined.status.is_success(), "{}", joined.body);
        let joined = site
            .call(
                Method::POST,
                &of_course,
                Some(&admin),
                &[],
                Some(json!({ "account": account })),
            )
            .await;
        assert!(joined.status.is_success(), "{}", joined.body);
    }
    let accounts = format!("/api/v1/identity/campuses/{campus}/accounts");
    let lists = [
        (accounts.clone(), "id"),
        (format!("{accounts}?ids={lin},{ada}"), "id"),
        (format!("{accounts}?q=park"), "id"),
        (
            format!("/api/v1/users/scopes/{campus}/roles/{manager}/members"),
            "account",
        ),
        (of_campus, "account"),
        (of_course, "account"),
        ("/api/v1/notify/recipients?q=park".to_owned(), "account"),
    ];
    for (path, field) in &lists {
        let there = listed(&site, &admin, path, field).await;
        assert!(there.contains(&lin) && there.contains(&ada), "{path}: {there:?}");
    }

    erased(&site, &lin).await;
    for (path, field) in &lists {
        let there = listed(&site, &admin, path, field).await;
        assert!(!there.contains(&lin) && there.contains(&ada), "{path}: {there:?}");
    }
    let deleted = listed(&site, &admin, &format!("{accounts}?status=deleted"), "id").await;
    assert_eq!(deleted, [lin]);
    site.drop().await;
}

#[tokio::test]
async fn the_people_who_hold_a_role_come_with_their_names_a_page_at_a_time() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus;
    let manager = site.roles["manager"].to_string();
    let mut people = Vec::new();
    for username in ["ada", "bob", "cid", "dan"] {
        let account = person(&site, &admin, username).await;
        let granted = site
            .call(
                Method::POST,
                &format!("/api/v1/access/scopes/{campus}/grants"),
                Some(&admin),
                &[],
                Some(json!({ "role": manager, "principal": account })),
            )
            .await;
        assert!(granted.status.is_success(), "{}", granted.body);
        people.push(account);
    }
    erased(&site, &people[2]).await;
    let members = format!("/api/v1/users/scopes/{campus}/roles/{manager}/members");

    let first = site
        .call(
            Method::GET,
            &format!("{members}?limit=2"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(first.status, StatusCode::OK, "{}", first.body);
    let named = |body: &serde_json::Value| -> Vec<String> {
        let items = body["items"].as_array().unwrap();
        items
            .iter()
            .map(|m| m["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(named(&first.body), ["dan", "bob"], "the last to receive it first");
    let dan = &first.body["items"][0];
    assert_eq!(dan["account"], people[3]);
    assert_eq!(dan["username"], "dan");
    assert_eq!(dan["status"], "active");
    assert!(dan["grant"].is_string());
    let after = first.body["next"].as_str().unwrap();
    let second = site
        .call(
            Method::GET,
            &format!("{members}?limit=2&after={after}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(named(&second.body), ["ada"]);
    assert!(second.body["next"].is_null());

    let bad = site
        .call(
            Method::GET,
            &format!("{members}?after=bm90LWEtZ3JhbnQ"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", bad.body);
    let ada = signed_in(&site, "ada").await;
    person(&site, &admin, "eve").await;
    let eve = signed_in(&site, "eve").await;
    let refused = site.call(Method::GET, &members, Some(&eve), &[], None).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.body);
    let allowed = site.call(Method::GET, &members, Some(&ada), &[], None).await;
    assert_eq!(allowed.status, StatusCode::OK, "a manager reviews the access");
    site.drop().await;
}
