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
// @package   kampus-access
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------
//! Seeing a course as another role through the server, as the client does: only what the role reads, only there, and
//! nothing changes, whatever the route.

use axum::http::{Method, StatusCode};
use kampus_server::wiring::registry::MODULES;
use serde_json::{Value, json};

use crate::furnished::furnished;
use crate::site::{Answer, Site, site};
use crate::tokens::{body, filled, operations, sample};

impl Site {
    /// Asks a path with a session.
    pub(crate) async fn get(&self, session: &str, path: &str) -> Answer {
        self.call(Method::GET, &format!("/api/v1{path}"), Some(session), &[], None)
            .await
    }

    /// Sees a scope as a role with a session.
    pub(crate) async fn see_as(&self, session: &str, scope: &str, role: &str) -> Answer {
        self.call(
            Method::POST,
            &format!("/api/v1/access/scopes/{scope}/view-as"),
            Some(session),
            &[],
            Some(json!({ "role": self.roles[role] })),
        )
        .await
    }
}

/// The codes of the permissions an answer lists.
fn codes(answer: &Answer) -> Vec<&str> {
    let listed = answer.body.as_array().unwrap();
    listed.iter().map(|p| p["code"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn a_course_is_seen_as_a_learner_until_the_person_leaves() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let read = site.get(&admin, &format!("/courses/courses/{course}")).await;
    let scope = read.body["scope"].as_str().unwrap().to_owned();
    let version = read.body["version"].to_string();
    let published = site
        .call(
            Method::PUT,
            &format!("/api/v1/courses/courses/{course}/state"),
            Some(&admin),
            &[("if-match", &format!("\"{version}\""))],
            Some(json!({ "to": "published" })),
        )
        .await;
    assert!(published.status.is_success(), "{}", published.body);
    let other = site.session("admin").await;

    assert_eq!(
        site.get(&admin, "/access/view-as").await.code(),
        "access.view_as_not_found"
    );
    let offered = site.get(&admin, &format!("/access/scopes/{scope}/view-as")).await;
    let offered: Vec<&str> = offered
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["template"].as_str().unwrap())
        .collect();
    assert!(offered.contains(&"learner"), "{offered:?}");

    let started = site.see_as(&admin, &scope, "learner").await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
    assert_eq!(started.body["role"]["template"], "learner");
    assert_eq!(
        site.get(&admin, "/access/view-as").await.body,
        started.body,
        "the client finds out what it shows"
    );

    let able = site
        .get(&admin, &format!("/access/scopes/{scope}/abilities"))
        .await;
    let able = codes(&able);
    assert!(able.contains(&"records.view_own"), "{able:?}");
    assert!(!able.contains(&"courses.course.update"), "{able:?}");
    let seen = site.get(&admin, &format!("/courses/courses/{course}")).await;
    assert_eq!(seen.status, StatusCode::OK, "{}", seen.body);
    let campus = site
        .get(&admin, &format!("/access/scopes/{}/abilities", site.campus))
        .await;
    assert!(codes(&campus).is_empty(), "nothing outside the scope");
    let me = site.get(&admin, "/identity/me").await;
    assert_eq!(me.status, StatusCode::OK, "the person is still who they are");
    let mine = site
        .get(&other, &format!("/access/scopes/{scope}/abilities"))
        .await;
    assert!(
        codes(&mine).contains(&"courses.course.update"),
        "another browser of the person is not touched"
    );
    let place = site.get(&admin, &format!("/courses/scopes/{scope}")).await;
    assert_eq!(
        (&place.body["course"], &place.body["seen"], &place.body["enters"]),
        (&json!(course), &json!(true), &json!(true)),
        "{}",
        place.body
    );

    let refused = site
        .call(
            Method::POST,
            &format!("/api/v1/courses/courses/{course}/sections"),
            Some(&admin),
            &[],
            Some(json!({ "title": "Unit 1", "place": { "at": "first" } })),
        )
        .await;
    assert_eq!(
        (refused.status, refused.code()),
        (StatusCode::FORBIDDEN, "access.view_as_read_only")
    );
    assert_eq!(
        site.see_as(&admin, &scope, "teacher").await.code(),
        "access.view_as_read_only"
    );

    let left = site
        .call(
            Method::DELETE,
            &format!("/api/v1/access/scopes/{scope}/view-as"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(left.status, StatusCode::NO_CONTENT, "{}", left.body);
    let able = site
        .get(&admin, &format!("/access/scopes/{scope}/abilities"))
        .await;
    assert!(codes(&able).contains(&"courses.course.update"));
    site.drop().await;
}

#[tokio::test]
async fn the_courses_of_a_category_seen_as_a_learner_are_the_pages_a_learner_reads() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (category, _) = site.open_course(&admin).await;
    for (code, published) in [("PHY102", false), ("PHY103", true), ("PHY104", false)] {
        let made = site
            .call(
                Method::POST,
                &format!("/api/v1/courses/categories/{category}/courses"),
                Some(&admin),
                &[],
                Some(json!({ "short_name": code, "full_name": code })),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        if published {
            site.publish(&admin, made.body["id"].as_str().unwrap()).await;
        }
    }
    let read = async || {
        let (mut pages, mut after) = (Vec::new(), String::new());
        loop {
            let path = format!("/courses/categories/{category}/courses?limit=1{after}");
            let page = site.get(&admin, &path).await;
            assert_eq!(page.status, StatusCode::OK, "{}", page.body);
            let items = page.body["items"].as_array().unwrap();
            assert_eq!(items.len(), 1);
            pages.push(items[0]["short_name"].as_str().unwrap().to_owned());
            match page.body["next"].as_str() {
                Some(next) => after = format!("&after={next}"),
                None => return pages,
            }
        }
    };
    assert_eq!(read().await, ["PHY101", "PHY102", "PHY103", "PHY104"]);
    let of = site.get(&admin, &format!("/courses/categories/{category}")).await;
    let started = site
        .see_as(&admin, of.body["scope"].as_str().unwrap(), "learner")
        .await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
    assert_eq!(read().await, ["PHY101", "PHY103"], "and no page is short");
    site.drop().await;
}

#[tokio::test]
async fn a_course_the_role_does_not_see_is_still_named_to_whoever_chose_it() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (category, _) = site.course(&admin).await;
    let unlisted = async |code: &str| {
        let made = site
            .call(
                Method::POST,
                &format!("/api/v1/courses/categories/{category}/courses"),
                Some(&admin),
                &[],
                Some(json!({ "short_name": code, "full_name": code, "visibility": { "mode": "hidden" } })),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        let text = |field: &str| made.body[field].as_str().unwrap().to_owned();
        (text("id"), text("scope"))
    };
    let (chosen, scope) = unlisted("PHY102").await;
    let (_, elsewhere) = unlisted("PHY103").await;
    let started = site.see_as(&admin, &scope, "learner").await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);

    let read = site.get(&admin, &format!("/courses/courses/{chosen}")).await;
    assert_eq!(read.status, StatusCode::NOT_FOUND, "it is hidden from learners");
    let place = site.get(&admin, &format!("/courses/scopes/{scope}")).await;
    assert_eq!(
        (&place.body["name"], &place.body["seen"], &place.body["enters"]),
        (&json!("PHY102"), &json!(false), &json!(false)),
        "{}",
        place.body
    );
    let hidden = site.get(&admin, &format!("/courses/scopes/{elsewhere}")).await;
    assert_eq!(
        (hidden.status, hidden.code()),
        (StatusCode::NOT_FOUND, "courses.scope_not_found")
    );
    site.drop().await;
}

#[tokio::test]
async fn signing_out_ends_what_the_browser_sees_as_another_role() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let started = site.see_as(&admin, &campus, "learner").await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);
    let out = site
        .call(
            Method::POST,
            "/api/v1/identity/auth/sign-out",
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(out.status, StatusCode::NO_CONTENT, "{}", out.body);
    let ended: Option<uuid::Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select object from {}.\"event\" where type_code = 'access.view_as_ended'",
        site.db.prefix().schema("events")
    )))
    .fetch_optional(site.db.pool())
    .await
    .unwrap();
    assert_eq!(
        ended.map(|id| id.to_string()).as_deref(),
        started.body["id"].as_str(),
        "and the audit log says so"
    );
    let again = site.session("admin").await;
    assert_eq!(
        site.get(&again, "/access/view-as").await.status,
        StatusCode::NOT_FOUND
    );
    site.drop().await;
}

#[tokio::test]
async fn an_api_token_sees_nothing_as_another_role() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let created = site
        .call(
            Method::POST,
            "/api/v1/identity/me/tokens",
            Some(&admin),
            &[],
            Some(
                json!({ "name": "viewer", "scopes": [{ "permission": "access.view_as", "scope": campus }] }),
            ),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    let bearer = format!("Bearer {}", created.body["token"].as_str().unwrap());
    let refused = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/view-as"),
            None,
            &[("authorization", &bearer)],
            Some(json!({ "role": site.roles["learner"] })),
        )
        .await;
    assert_eq!(refused.code(), "access.token_personal", "{}", refused.body);
    site.drop().await;
}

/// Whether an operation is declared to be served to whoever sees as another role.
fn served(method: &Method, path: &str) -> bool {
    let (module, inner) = path.trim_start_matches('/').split_once('/').unwrap();
    MODULES
        .iter()
        .filter(|m| m.name == module)
        .flat_map(|m| m.operations.iter().flat_map(|list| list.iter()))
        .any(|op| {
            op.while_viewing
                && op.path.trim_start_matches('/') == inner
                && op.method.as_str().eq_ignore_ascii_case(method.as_str())
        })
}

#[tokio::test]
async fn no_route_changes_anything_for_whoever_sees_as_another_role() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ids = furnished(&site, &admin).await;
    let started = site.see_as(&admin, &site.campus.to_string(), "learner").await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.body);

    let mut wrong = Vec::new();
    for (method, path, schema) in operations() {
        let name = format!("{method} {path}");
        if served(&method, &path) {
            continue;
        }
        let uri = format!("/api/v1{}", filled(&path, &ids));
        let sent: Option<Value> =
            body(&name, &ids).or_else(|| (!schema.is_null()).then(|| sample("", &schema, &ids)));
        let answer = site
            .call(method.clone(), &uri, Some(&admin), &[("if-match", "\"1\"")], sent)
            .await;
        let right = if method == Method::GET {
            !answer.status.is_server_error() && !answer.code().ends_with("sign_in_required")
        } else {
            answer.status == StatusCode::FORBIDDEN && answer.code() == "access.view_as_read_only"
        };
        if !right {
            wrong.push(format!("{name}: {} {}", answer.status, answer.code()));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} operations:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    site.drop().await;
}
