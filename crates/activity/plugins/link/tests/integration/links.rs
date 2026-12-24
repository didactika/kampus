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
// @package   kampus-activity-link
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A link through its routes: what it refuses, and where it opens for whom.

use axum::http::{Method, StatusCode, header};
use serde_json::json;

use super::support::site::site;

/// The type.
const TYPE: &str = "activity_link";

#[tokio::test]
async fn an_address_that_could_run_something_is_refused_when_it_is_written() {
    let site = site().await;
    let course = site.course("L1").await;
    for (address, rule) in [
        ("", "required"),
        ("javascript:alert(1)", "url"),
        ("https://a:b@example.org", "url"),
    ] {
        let refused = site
            .add(&course, TYPE, "Library", json!({ "address": address }))
            .await;
        assert_eq!(
            refused.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{address}: {refused:?}"
        );
        assert_eq!(
            refused.body["fields"][0]["field"], "settings.address",
            "{refused:?}"
        );
        assert_eq!(refused.body["fields"][0]["rule"], rule, "{refused:?}");
    }
    let link = site
        .add(&course, TYPE, "Library", json!({ "address": "example.org" }))
        .await
        .ok()
        .id();
    let changed = site
        .change(&link, json!({ "settings": { "address": "data:text/html,x" } }))
        .await;
    assert_eq!(changed.status, StatusCode::UNPROCESSABLE_ENTITY, "{changed:?}");
    let read = site
        .get(&site.admin, &format!("/activity_link/links/{link}"))
        .await
        .ok();
    assert_eq!(
        read.body,
        json!({ "address": "https://example.org/", "site": "example.org", "opens": "new_tab", "refused": false })
    );
    site.drop().await;
}

#[tokio::test]
async fn a_link_is_seen_inside_the_page_only_for_the_sites_of_the_campus() {
    let site = site().await;
    let course = site.course("L2").await;
    let learner = site.person("lea").await;
    site.enrol(&course, "learner", &[&learner]).await;
    let link = site
        .add(
            &course,
            TYPE,
            "Video",
            json!({ "address": "https://video.example.org/1?a=1&b=\"2", "opens": "inside" }),
        )
        .await
        .ok()
        .id();
    let path = format!("/activity_link/links/{link}");
    let before = site.get(&learner.session, &path).await.ok();
    assert_eq!(
        (&before.body["opens"], &before.body["refused"]),
        (&json!("new_tab"), &json!(false))
    );
    let built = site.get(&site.admin, &path).await.ok();
    assert_eq!(built.body["refused"], true);
    let frame = site.get(&learner.session, &format!("{path}/frame")).await;
    assert_eq!(
        (frame.status, frame.code()),
        (StatusCode::NOT_FOUND, "activity_link.not_inside")
    );

    let refused = site
        .setting(
            &learner.session,
            "activity_link.embed_sites",
            json!("video.example.org"),
        )
        .await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{refused:?}");
    site.setting(
        &site.admin,
        "activity_link.embed_sites",
        json!("video.example.org"),
    )
    .await
    .ok();
    let after = site.get(&learner.session, &path).await.ok();
    assert_eq!(
        (&after.body["opens"], &after.body["refused"]),
        (&json!("inside"), &json!(false))
    );
    let frame = site.get(&learner.session, &format!("{path}/frame")).await.ok();
    let policy = frame.headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
    assert!(
        policy.contains("frame-src https://video.example.org;") && policy.contains("frame-ancestors 'self'"),
        "{policy}"
    );
    let page = frame.body.as_str().unwrap();
    assert!(
        page.contains("src=\"https://video.example.org/1?a=1&amp;b=%222\""),
        "{page}"
    );

    let outsider = site.person("otto").await;
    for path in [path.clone(), format!("{path}/frame")] {
        assert_eq!(
            site.get(&outsider.session, &path).await.status,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            site.call(Method::GET, &path, None, None).await.status,
            StatusCode::NOT_FOUND
        );
    }

    site.setting(
        &site.admin,
        "activity_link.embed_sites",
        json!("kampus.test\n*.kampus.test"),
    )
    .await
    .ok();
    let settings = json!({ "address": "https://kampus.test/api/v1/files/1", "opens": "inside" });
    let own = site.add(&course, TYPE, "Campus", settings).await.ok().id();
    let read = site
        .get(&site.admin, &format!("/activity_link/links/{own}"))
        .await
        .ok();
    assert_eq!(
        (&read.body["opens"], &read.body["refused"]),
        (&json!("new_tab"), &json!(true))
    );
    assert_eq!(
        site.get(&site.admin, "/activity_link/links/none").await.status,
        StatusCode::NOT_FOUND
    );
    site.drop().await;
}
