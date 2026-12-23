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

//! The policies of a campus, and what an officer reads and decides about the requests of its people.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::site::{Site, site};

/// Calls the API with a session and answers the body of a success.
async fn done(site: &Site, method: Method, path: &str, session: &str, body: Option<Value>) -> Value {
    let answer = site.call(method, path, Some(session), &[], body).await;
    assert!(answer.status.is_success(), "{path}: {}", answer.body);
    answer.body
}

#[tokio::test]
async fn a_visitor_reads_the_policies_before_signing_up_and_nothing_in_them_runs() {
    let site = site().await;
    let admin = site.session("admin").await;
    done(
        &site,
        Method::POST,
        "/api/v1/privacy/policies",
        &admin,
        Some(json!({
            "code": "Terms",
            "title": "Terms of use",
            "body": "<p>Be kind.</p><script>alert(1)</script><p onclick=\"x()\">Always.</p>",
        })),
    )
    .await;
    let read = site
        .call(Method::GET, "/api/v1/privacy/policies", None, &[], None)
        .await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(read.body[0]["code"], "terms");
    assert_eq!(read.body[0]["accepted_at"], Value::Null);
    assert_eq!(read.body[0]["body"], "<p>Be kind.</p><p>Always.</p>");
    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let pending = done(&site, Method::GET, "/api/v1/privacy/policies/pending", &lea, None).await;
    assert_eq!(pending[0]["version"], 1);
    done(
        &site,
        Method::POST,
        "/api/v1/privacy/policies/terms/acceptance",
        &lea,
        Some(json!({ "version": 1 })),
    )
    .await;
    let pending = done(&site, Method::GET, "/api/v1/privacy/policies/pending", &lea, None).await;
    assert_eq!(pending, json!([]));
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn an_officer_reads_the_requests_of_the_campus_by_name_and_tells_why_one_is_rejected() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let (_, max) = site.learner(&admin, "max@example.org").await;
    let named = site
        .call(
            Method::PUT,
            "/api/v1/users/me/profile",
            Some(&lea),
            &[("if-match", "\"0\"")],
            Some(json!({ "given_name": "Lea" })),
        )
        .await;
    assert_eq!(named.status, StatusCode::OK);
    let requests = "/api/v1/privacy/requests";
    let deletion = done(
        &site,
        Method::POST,
        requests,
        &lea,
        Some(json!({ "kind": "deletion", "reason": "I am leaving" })),
    )
    .await;
    for _ in 0..2 {
        done(
            &site,
            Method::POST,
            requests,
            &max,
            Some(json!({ "kind": "export" })),
        )
        .await;
    }
    let campus = format!("/api/v1/privacy/campuses/{}/requests", site.campus);
    let refused = site.call(Method::GET, &campus, Some(&max), &[], None).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);

    let first = done(&site, Method::GET, &format!("{campus}?limit=2"), &admin, None).await;
    assert_eq!(first["items"].as_array().unwrap().len(), 2);
    let after = first["next"].as_str().unwrap();
    let rest = done(
        &site,
        Method::GET,
        &format!("{campus}?limit=2&after={after}"),
        &admin,
        None,
    )
    .await;
    assert_eq!(rest["next"], Value::Null);
    assert_eq!(rest["items"][0]["name"], "Lea");
    assert_eq!(rest["items"][0]["id"], deletion["id"]);
    let waiting = done(
        &site,
        Method::GET,
        &format!("{campus}?kind=deletion&state=awaiting_approval"),
        &admin,
        None,
    )
    .await;
    assert_eq!(waiting["items"].as_array().unwrap().len(), 1);

    done(
        &site,
        Method::POST,
        "/api/v1/privacy/holds",
        &admin,
        Some(json!({ "account": lea_id, "reason": "Open claim" })),
    )
    .await;
    let holds = done(
        &site,
        Method::GET,
        &format!("/api/v1/privacy/accounts/{lea_id}/holds"),
        &admin,
        None,
    )
    .await;
    assert_eq!(holds[0]["reason"], "Open claim");
    let listed = done(&site, Method::GET, "/api/v1/privacy/holds", &admin, None).await;
    assert_eq!(listed[0]["name"], "Lea");

    let decision = format!("{requests}/{}/decision", deletion["id"].as_str().unwrap());
    let silent = site
        .call(
            Method::POST,
            &decision,
            Some(&admin),
            &[],
            Some(json!({ "approve": false })),
        )
        .await;
    assert_eq!(silent.code(), "privacy.reason_invalid", "a rejection says why");
    done(
        &site,
        Method::POST,
        &decision,
        &admin,
        Some(json!({ "approve": false, "reason": "An open claim keeps your records" })),
    )
    .await;
    let told = done(&site, Method::GET, requests, &lea, None).await;
    assert_eq!(told[0]["state"], "rejected");
    assert_eq!(told[0]["decision_reason"], "An open claim keeps your records");

    done(
        &site,
        Method::POST,
        requests,
        &admin,
        Some(json!({ "account": lea_id })),
    )
    .await;
    let mine = done(&site, Method::GET, requests, &lea, None).await;
    assert_eq!(
        mine.as_array().unwrap().len(),
        2,
        "a person sees what an officer asked about them"
    );
    site.drop().await;
}
