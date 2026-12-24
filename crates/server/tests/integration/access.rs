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

//! Access through the server, as its administration uses it: the catalogue of permissions, the roles of a
//! campus and their values, grants, overrides and the explanation of a check.

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::site::site;

#[tokio::test]
async fn the_roles_of_a_campus_are_read_created_and_changed_through_the_server() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();

    let permissions = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/permissions"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(permissions.status, StatusCode::OK, "{}", permissions.body);
    let review = permissions
        .body
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["code"] == "access.review")
        .unwrap();
    assert_eq!(
        (review["kind"].as_str(), review["risks"][0].as_str()),
        (Some("read"), Some("personal_data"))
    );

    let roles = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/roles"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(roles.status, StatusCode::OK, "{}", roles.body);
    assert!(
        roles
            .body
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["template"] == "teacher" && r["values"].as_object().is_some_and(|v| !v.is_empty()))
    );

    let created = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/roles"),
            Some(&admin),
            &[],
            Some(
                json!({ "short_name": "assistant", "template": "non_editing_teacher", "kinds": ["course"] }),
            ),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["kinds"], json!(["course"]));
    let role = created.body["id"].as_str().unwrap().to_owned();

    let forbidden = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/roles/{role}/permissions/access.review"),
            Some(&admin),
            &[("if-match", "\"1\"")],
            Some(json!({ "value": "forbid" })),
        )
        .await;
    assert_eq!(forbidden.status, StatusCode::OK, "{}", forbidden.body);
    assert_eq!(forbidden.body["values"]["access.review"], "forbid");
    let taken = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/roles/{role}/permissions/access.review"),
            Some(&admin),
            &[("if-match", "\"2\"")],
            Some(json!({ "value": null })),
        )
        .await;
    assert!(
        taken.body["values"].get("access.review").is_none(),
        "{}",
        taken.body
    );
    let factor = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/roles/{role}/second-factor"),
            Some(&admin),
            &[("if-match", "\"3\"")],
            Some(json!({ "required": true })),
        )
        .await;
    assert_eq!(factor.body["second_factor_required"], true, "{}", factor.body);

    site.drop().await;
}

#[tokio::test]
async fn a_role_is_changed_reset_and_deleted_from_the_version_someone_read() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let created = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/roles"),
            Some(&admin),
            &[],
            Some(json!({ "short_name": "Assistant", "template": "teacher", "kinds": ["course"] })),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(
        (&created.body["short_name"], &created.body["standard"]),
        (&json!("Assistant"), &json!(false))
    );
    let role = format!("/api/v1/access/roles/{}", created.body["id"].as_str().unwrap());
    let change = json!({ "short_name": "Tutor", "values": { "access.grant.create": "deny" } });
    let without = site
        .call(Method::PATCH, &role, Some(&admin), &[], Some(change.clone()))
        .await;
    assert_eq!(
        (without.status, without.code()),
        (StatusCode::PRECONDITION_FAILED, "module.if_match_required")
    );
    let first = [("if-match", "\"1\"")];
    let changed = site
        .call(Method::PATCH, &role, Some(&admin), &first, Some(change.clone()))
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.body);
    assert_eq!(
        (&changed.body["short_name"], &changed.body["version"]),
        (&json!("Tutor"), &json!(2))
    );
    let stale = site
        .call(Method::PATCH, &role, Some(&admin), &first, Some(change))
        .await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::PRECONDITION_FAILED, "access.role_changed")
    );

    let differences = site
        .call(
            Method::GET,
            &format!("{role}/template-differences"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(
        differences.body,
        json!([{ "permission": "access.grant.create", "role": "deny", "template": "allow" }])
    );
    let reset = format!("{role}/reset");
    let old = site.call(Method::POST, &reset, Some(&admin), &first, None).await;
    assert_eq!(old.status, StatusCode::PRECONDITION_FAILED);
    let second = [("if-match", "\"2\"")];
    let done = site.call(Method::POST, &reset, Some(&admin), &second, None).await;
    assert_eq!(
        done.body["values"]["access.grant.create"], "allow",
        "{}",
        done.body
    );

    let third = [("if-match", "\"3\"")];
    let deleted = site.call(Method::DELETE, &role, Some(&admin), &third, None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.body);
    let gone = site.call(Method::GET, &role, Some(&admin), &[], None).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_scope_grants_overrides_and_explains_through_the_server() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let principal = me.body["id"].as_str().unwrap().to_owned();
    let manager = site.roles["manager"].to_string();

    let granted = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/grants"),
            Some(&admin),
            &[],
            Some(json!({ "role": manager, "principal": principal })),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.body);
    let grant = granted.body["id"].as_str().unwrap().to_owned();
    let again = site
        .call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/grants"),
            Some(&admin),
            &[],
            Some(json!({ "role": manager, "principal": principal, "until": "2100-01-01T00:00:00Z" })),
        )
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    assert_eq!(
        again.body["id"],
        grant.as_str(),
        "the grant there was, with its new end"
    );
    let grants = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/grants"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(
        grants
            .body
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["id"] == grant.as_str() && g["origin"].is_string()),
        "{}",
        grants.body
    );

    let overridden = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/scopes/{campus}/overrides/{manager}/access.review"),
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": "deny" })),
        )
        .await;
    assert_eq!(overridden.status, StatusCode::NO_CONTENT, "{}", overridden.body);
    let stale = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/scopes/{campus}/overrides/{manager}/access.review"),
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": null })),
        )
        .await;
    assert_eq!(
        (stale.status, stale.code()),
        (StatusCode::PRECONDITION_FAILED, "access.override_changed")
    );
    let overrides = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/overrides"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(overrides.body[0]["value"], "deny", "{}", overrides.body);

    let explained = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/explain?principal={principal}&permission=access.review"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(explained.status, StatusCode::OK, "{}", explained.body);
    assert_eq!(
        (
            explained.body["allowed"].as_bool(),
            explained.body["rule"].as_str()
        ),
        (Some(true), Some("allowed"))
    );
    assert!(
        explained.body["grants"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["role"] == manager.as_str() && g["value"] == "deny")
    );

    let held = site
        .call(
            Method::GET,
            &format!("/api/v1/access/principals/{principal}/grants"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(
        held.body
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["id"] == grant.as_str() && g["scope_kind"] == "campus"),
        "{}",
        held.body
    );

    let revoked = site
        .call(
            Method::DELETE,
            &format!("/api/v1/access/grants/{grant}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(revoked.status, StatusCode::NO_CONTENT, "{}", revoked.body);
    site.drop().await;
}

#[tokio::test]
async fn a_visitor_reviews_nothing_of_access() {
    let site = site().await;
    let campus = site.campus.to_string();
    let visitor = site
        .call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/roles"),
            None,
            &[],
            None,
        )
        .await;
    assert_eq!(visitor.status, StatusCode::FORBIDDEN, "a visitor reviews nothing");
    site.drop().await;
}

#[tokio::test]
async fn an_administrator_role_keeps_every_permission_its_template_allows() {
    let site = site().await;
    let admin = site.session("admin").await;
    let admin_role = site.roles["campus_administrator"].to_string();
    let kept = site
        .call(
            Method::PUT,
            &format!("/api/v1/access/roles/{admin_role}/permissions/access.role.manage"),
            Some(&admin),
            &[("if-match", "\"1\"")],
            Some(json!({ "value": "deny" })),
        )
        .await;
    assert_eq!(kept.code(), "access.permission_protected", "{}", kept.body);
    let read = site
        .call(
            Method::GET,
            &format!("/api/v1/access/roles/{admin_role}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert!(
        read.body["protected"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "access.role.manage"),
        "{}",
        read.body
    );

    site.drop().await;
}

#[tokio::test]
async fn the_grants_of_a_scope_are_read_by_role_and_a_part_at_a_time() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let manager = site.roles["manager"].to_string();
    let mut people = Vec::new();
    for username in ["ana", "bea", "cai"] {
        let made = site
            .call(
                Method::POST,
                &format!("/api/v1/identity/campuses/{campus}/service-accounts"),
                Some(&admin),
                &[],
                Some(json!({ "username": username })),
            )
            .await;
        let principal = made.body["id"].as_str().unwrap().to_owned();
        site.call(
            Method::POST,
            &format!("/api/v1/access/scopes/{campus}/grants"),
            Some(&admin),
            &[],
            Some(json!({ "role": manager, "principal": principal })),
        )
        .await;
        people.push(principal);
    }
    let read = async |query: &str| {
        site.call(
            Method::GET,
            &format!("/api/v1/access/scopes/{campus}/grants?{query}"),
            Some(&admin),
            &[],
            None,
        )
        .await
    };
    let first = read(&format!("role={manager}&limit=2")).await;
    let first = first.body.as_array().unwrap().clone();
    assert_eq!(first.len(), 2);
    assert_eq!(first[0]["principal"], people[2], "newest first");
    let after = first[1]["id"].as_str().unwrap();
    let rest = read(&format!("role={manager}&limit=2&after={after}")).await;
    assert_eq!(rest.body.as_array().unwrap().len(), 1);
    assert_eq!(rest.body[0]["principal"], people[0]);
    assert_eq!(read("limit=5000").await.code(), "common.page_invalid");
    site.drop().await;
}
