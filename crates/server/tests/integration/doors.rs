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

//! How people come in: the options of the sign-in page, an invitation sent again, a browser that signs in or links an
//! identity through a provider, and the door of a course for someone who may enrol themselves.

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode, header};
use kampus_settings::Settings;
use openidconnect::reqwest;
use openidconnect::url::Url;
use serde_json::{Value, json};

use crate::site::{Answer, CLIENT, PASSWORD, Site, site};

impl Site {
    /// Adds an identity provider that asks the owner to confirm each link.
    async fn provider(&self, admin: &str, issuer: &str) -> String {
        let base = std::env::var("KAMPUS_TEST_OIDC_URL").expect("KAMPUS_TEST_OIDC_URL is set");
        let added = self
            .call(
                Method::POST,
                &format!("/api/v1/identity/campuses/{}/identity-providers", self.campus),
                Some(admin),
                &[],
                Some(json!({
                    "name": "University",
                    "issuer": format!("{base}/{issuer}"),
                    "client": "kampus",
                    "client_secret": "provider secret",
                    "linking_policy": "confirm",
                })),
            )
            .await;
        assert_eq!(added.status, StatusCode::CREATED, "{}", added.body);
        added.body["id"].as_str().unwrap().to_owned()
    }

    /// Goes through a provider as a browser does and answers where the site sends it.
    async fn browse_through(&self, provider: &str, query: &str) -> Answer {
        let start = self
            .call(
                Method::GET,
                &format!("/api/v1/identity/auth/oidc/{provider}/start{query}"),
                None,
                &[],
                None,
            )
            .await;
        let flow = start.headers[header::SET_COOKIE].to_str().unwrap();
        let flow = flow.split(';').next().unwrap().to_owned();
        let browser = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let there = browser
            .get(start.headers[header::LOCATION].to_str().unwrap())
            .send()
            .await
            .unwrap();
        let back = Url::parse(there.headers()["location"].to_str().unwrap()).unwrap();
        assert!(
            back.as_str().starts_with(&format!("{CLIENT}/api/v1/identity/")),
            "the browser comes back to the web client: {back}"
        );
        let query: BTreeMap<String, String> = back.query_pairs().into_owned().collect();
        self.call(
            Method::GET,
            &format!(
                "/api/v1/identity/auth/oidc/{provider}/callback?code={}&state={}",
                query["code"], query["state"]
            ),
            None,
            &[("cookie", &flow), ("accept", "text/html,application/xhtml+xml")],
            None,
        )
        .await
    }

    /// Reads a path with a session.
    async fn read(&self, path: &str, session: &str) -> Value {
        let found = self.call(Method::GET, path, Some(session), &[], None).await;
        assert_eq!(found.status, StatusCode::OK, "{}", found.body);
        found.body
    }
}

/// Where an answer sends the browser.
fn location(answer: &Answer) -> &str {
    assert_eq!(answer.status, StatusCode::SEE_OTHER, "{}", answer.body);
    answer.headers[header::LOCATION].to_str().unwrap()
}

#[tokio::test]
async fn the_sign_in_page_knows_how_people_come_in_and_an_invitation_is_sent_again() {
    let site = site().await;
    let admin = site.session("admin").await;
    let provider = site.provider(&admin, "door-options").await;
    let options = "/api/v1/identity/auth/options";
    let asked = site.call(Method::GET, options, None, &[], None).await;
    assert_eq!(
        asked.body,
        json!({ "self_sign_up": false, "providers": [{ "id": provider, "name": "University" }] })
    );
    site.context
        .service::<Settings>()
        .unwrap()
        .set_as_operator("identity.self_sign_up", site.campus, Some(json!(true)), false)
        .await
        .unwrap();
    let asked = site.call(Method::GET, options, None, &[], None).await;
    assert_eq!(asked.body["self_sign_up"], true);

    let invited = site
        .call(
            Method::POST,
            &format!("/api/v1/identity/campuses/{}/accounts", site.campus),
            Some(&admin),
            &[],
            Some(json!({ "email": "lea@example.org" })),
        )
        .await;
    let first = site.token_sent_to("lea@example.org");
    let again = format!(
        "/api/v1/identity/accounts/{}/invitation",
        invited.body["id"].as_str().unwrap()
    );
    let visitor = site
        .call(Method::POST, &again, None, &[("x-kampus", "1")], None)
        .await;
    assert!(visitor.status.is_client_error(), "a visitor sends no invitation");
    let sent = site.call(Method::POST, &again, Some(&admin), &[], None).await;
    assert_eq!(sent.status, StatusCode::ACCEPTED, "{}", sent.body);
    let second = site.token_sent_to("lea@example.org");
    let accept = |token: String| {
        let site = &site;
        async move {
            site.call(
                Method::POST,
                "/api/v1/identity/auth/invitations/accept",
                None,
                &[],
                Some(json!({ "token": token, "password": PASSWORD })),
            )
            .await
        }
    };
    assert_eq!(
        accept(first).await.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the new link replaces the one sent before"
    );
    assert_eq!(accept(second).await.status, StatusCode::NO_CONTENT);
    let late = site.call(Method::POST, &again, Some(&admin), &[], None).await;
    assert_eq!(late.code(), "identity.not_invited");
    site.drop().await;
}

#[tokio::test]
async fn a_browser_links_an_identity_from_the_account_signs_in_with_it_and_takes_it_away() {
    let site = site().await;
    let admin = site.session("admin").await;
    let provider = site.provider(&admin, "stranger").await;
    let (_, lea) = site.learner(&admin, "lea@example.org").await;

    let unknown = site.browse_through(&provider, "").await;
    assert!(
        location(&unknown).starts_with(&format!("{CLIENT}/sign-in#link=")),
        "someone the site does not know signs in first, then confirms the link"
    );
    let asked = site.browse_through(&provider, "?link=true").await;
    let link = location(&asked)
        .strip_prefix(&format!("{CLIENT}/account?tab=access#link="))
        .expect("the browser goes back to the account that asked")
        .to_owned();
    let confirmed = site
        .call(
            Method::POST,
            "/api/v1/identity/me/identity-links",
            Some(&lea),
            &[],
            Some(json!({ "link": link })),
        )
        .await;
    assert_eq!(confirmed.status, StatusCode::NO_CONTENT, "{}", confirmed.body);
    let links = site.read("/api/v1/identity/me/identity-links", &lea).await;
    assert_eq!(links[0]["name"], "University");
    assert_eq!(links.as_array().unwrap().len(), 1);

    let known = site.browse_through(&provider, "").await;
    assert_eq!(location(&known), format!("{CLIENT}/"));
    let me = site.read("/api/v1/identity/me", &known.session()).await;
    assert_eq!(me["email"], "lea@example.org");

    let mine = format!(
        "/api/v1/identity/me/identity-links/{}",
        links[0]["id"].as_str().unwrap()
    );
    let other = site.call(Method::DELETE, &mine, Some(&admin), &[], None).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND, "nobody else takes it away");
    let gone = site.call(Method::DELETE, &mine, Some(&lea), &[], None).await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT, "{}", gone.body);
    assert_eq!(
        site.read("/api/v1/identity/me/identity-links", &lea).await,
        json!([])
    );

    let refused = site
        .call(
            Method::GET,
            &format!("/api/v1/identity/auth/oidc/{provider}/callback?error=access_denied"),
            None,
            &[("accept", "text/html")],
            None,
        )
        .await;
    assert_eq!(
        location(&refused),
        format!("{CLIENT}/sign-in?problem=identity.oidc_refused")
    );
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn the_door_of_a_course_says_what_each_way_in_asks_and_who_is_already_in() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let door = format!("/api/v1/enrol/courses/{course}/door");
    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    assert_eq!(
        site.call(Method::GET, &door, Some(&lea), &[], None).await.status,
        StatusCode::OK,
        "whoever sees the course sees its door"
    );
    let mut ways = Vec::new();
    for body in [
        json!({ "method": "self", "name": "Approval", "requires_approval": true }),
        json!({ "method": "self", "name": "Key", "key": "physics-2030", "default_days": 90 }),
        json!({ "method": "self", "name": "Later", "open_from": "2099-01-01T00:00:00Z" }),
        json!({ "method": "self", "name": "Past", "open_until": "2020-01-01T00:00:00Z" }),
        json!({ "method": "self", "name": "Off", "enabled": false }),
        json!({ "method": "manual", "name": "By hand" }),
    ] {
        let mut body = body;
        body["role"] = json!(site.roles["learner"]);
        let made = site
            .call(
                Method::POST,
                &format!("/api/v1/enrol/courses/{course}/enrolment-instances"),
                Some(&admin),
                &[],
                Some(body),
            )
            .await;
        assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
        ways.push(made.body["id"].as_str().unwrap().to_owned());
    }
    let found = site.read(&door, &lea).await;
    let told: Vec<(&str, &str, bool, bool)> = found["ways"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["name"].as_str().unwrap(),
                w["state"].as_str().unwrap(),
                w["needs_key"].as_bool().unwrap(),
                w["needs_approval"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("Approval", "open", false, true),
            ("Key", "open", true, false),
            ("Later", "not_yet", false, false),
        ],
        "neither the closed, nor the disabled, nor the ones by hand"
    );
    assert_eq!(
        (&found["enrolled"], &found["request"]),
        (&json!(false), &Value::Null)
    );

    assert_eq!(
        site.read(&door, &admin).await["ways"],
        json!([]),
        "who runs the course needs no way in"
    );

    let asked = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/enrolment-instances/{}/self", ways[0]),
            Some(&lea),
            &[],
            Some(json!({ "message": "I would like to join" })),
        )
        .await;
    assert_eq!(asked.status, StatusCode::ACCEPTED, "{}", asked.body);
    assert_eq!(site.read(&door, &lea).await["request"], asked.body["request"]);
    let mine = site.read("/api/v1/enrol/me/requests", &lea).await;
    assert_eq!(mine[0]["course_name"], "Physics I");
    let withdrawn = site
        .call(
            Method::DELETE,
            &format!(
                "/api/v1/enrol/enrolment-requests/{}",
                mine[0]["id"].as_str().unwrap()
            ),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(withdrawn.status, StatusCode::NO_CONTENT);
    assert_eq!(site.read("/api/v1/enrol/me/requests", &lea).await, json!([]));

    let joined = site
        .call(
            Method::POST,
            &format!("/api/v1/enrol/enrolment-instances/{}/self", ways[1]),
            Some(&lea),
            &[],
            Some(json!({ "key": "physics-2030" })),
        )
        .await;
    assert_eq!(joined.status, StatusCode::CREATED, "{}", joined.body);
    let inside = site.read(&door, &lea).await;
    assert_eq!(inside["enrolled"], true);
    assert_eq!(inside["ways"], json!([]), "who is in needs no way in");
    site.drop().await;
}
