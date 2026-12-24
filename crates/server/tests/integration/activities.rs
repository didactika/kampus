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

//! Activities through the server, as a client sees them: a page and a file material added to a section,
//! read by a learner, moved, deleted to the bin and restored, and found by an identifier of another system.

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::site::site;

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one session read from top to bottom")]
async fn a_teacher_builds_a_section_with_a_page_and_a_file_and_a_learner_reads_them() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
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
    let types = site
        .call(Method::GET, "/api/v1/activities/types", Some(&admin), &[], None)
        .await;
    let codes: Vec<&str> = types
        .body
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["code"].as_str())
        .collect();
    for own in ["activities.file", "activities.page"] {
        assert!(codes.contains(&own), "{}", types.body);
    }

    let page = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&admin),
            &[],
            Some(
                json!({ "type": "activities.page", "title": "Welcome", "settings": { "content": "Hello" } }),
            ),
        )
        .await;
    assert_eq!(page.status, StatusCode::CREATED, "{}", page.body);
    let page_id = page.body["id"].as_str().unwrap().to_owned();
    let material = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&admin),
            &[],
            Some(json!({ "type": "activities.file", "title": "Syllabus" })),
        )
        .await;
    let material_id = material.body["id"].as_str().unwrap().to_owned();
    let upload = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(&admin),
            &[],
            Some(json!({ "area": "activities.material", "scope": site.campus.to_string(), "name": "syllabus.txt", "size": 8 })),
        )
        .await;
    assert_eq!(upload.status, StatusCode::CREATED, "{}", upload.body);
    let upload = upload.body["id"].as_str().unwrap().to_owned();
    site.send_bytes(
        Method::PUT,
        &format!("/api/v1/files/uploads/{upload}"),
        &admin,
        b"syllabus",
    )
    .await;
    let file = site
        .call(
            Method::POST,
            &format!("/api/v1/files/uploads/{upload}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    let file = file.body["id"].as_str().unwrap().to_owned();
    let attached = site
        .call(
            Method::PUT,
            &format!("/api/v1/activities/course-modules/{material_id}/file"),
            Some(&admin),
            &[],
            Some(json!({ "file": file })),
        )
        .await;
    assert_eq!(attached.status, StatusCode::OK, "{}", attached.body);

    let (lea, learner) = site.learner(&admin, "lea@example.org").await;
    site.enrol(&admin, &course, &lea, "learner").await;
    let listed = site
        .call(
            Method::GET,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&learner),
            &[],
            None,
        )
        .await;
    assert_eq!(listed.body.as_array().unwrap().len(), 2, "{}", listed.body);
    let link = site
        .call(
            Method::POST,
            &format!("/api/v1/files/files/{file}/url"),
            Some(&learner),
            &[],
            None,
        )
        .await;
    assert_eq!(link.status, StatusCode::OK, "{}", link.body);
    let denied = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&learner),
            &[],
            Some(json!({ "type": "activities.page", "title": "Mine" })),
        )
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);

    let removed = site
        .call(
            Method::DELETE,
            &format!("/api/v1/activities/course-modules/{page_id}"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let bin = site
        .call(
            Method::GET,
            &format!("/api/v1/activities/courses/{course}/bin"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(bin.body[0]["title"], "Welcome", "{}", bin.body);
    let restored = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/course-modules/{page_id}/restore"),
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(restored.status, StatusCode::OK, "{}", restored.body);

    let by_reference = format!("/api/v1/activities/sections/{section}/course-modules/by-reference/sis/M-1");
    let fields = json!({ "type": "activities.page", "title": "Synced" });
    let first = site
        .call(
            Method::PUT,
            &by_reference,
            Some(&admin),
            &[],
            Some(fields.clone()),
        )
        .await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    let again = site
        .call(Method::PUT, &by_reference, Some(&admin), &[], Some(fields))
        .await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.body);
    site.drop().await;
}

#[tokio::test]
async fn a_course_module_starts_again_and_a_course_tells_what_there_is_to_do() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (lea, learner) = site.learner(&admin, "lea@example.org").await;
    site.enrol(&admin, &course, &lea, "learner").await;
    let sections = site
        .get(&admin, &format!("/courses/courses/{course}/sections"))
        .await;
    let section = sections.body[0]["id"].as_str().unwrap().to_owned();
    let page = site
        .call(
            Method::POST,
            &format!("/api/v1/activities/sections/{section}/course-modules"),
            Some(&admin),
            &[],
            Some(
                json!({ "type": "activities.page", "title": "Guide", "settings": { "content": "Read it" } }),
            ),
        )
        .await;
    let page = page.body["id"].as_str().unwrap().to_owned();

    let overview = format!("/activities/courses/{course}/overview");
    let told = site.get(&learner, &overview).await;
    assert_eq!(told.status, StatusCode::OK, "{}", told.body);
    assert_eq!(told.body[0]["module"], json!(page));
    assert!(told.body[0]["handed_in"].is_null(), "{}", told.body);
    let unknown = format!("/activities/courses/{}/overview", uuid::Uuid::now_v7());
    assert_eq!(site.get(&learner, &unknown).await.status, StatusCode::NOT_FOUND);

    let reset = format!("/api/v1/activities/course-modules/{page}/reset");
    let post =
        async |session: Option<&str>, path: &str| site.call(Method::POST, path, session, &[], None).await;
    assert_eq!(post(None, &reset).await.status, StatusCode::FORBIDDEN);
    assert_eq!(post(Some(&learner), &reset).await.status, StatusCode::FORBIDDEN);
    let done = post(Some(&admin), &reset).await;
    assert_eq!(done.status, StatusCode::OK, "{}", done.body);
    assert_eq!(done.body["settings"]["content"], "Read it");
    let unknown = format!("/api/v1/activities/course-modules/{}/reset", uuid::Uuid::now_v7());
    assert_eq!(post(Some(&admin), &unknown).await.status, StatusCode::NOT_FOUND);
    site.drop().await;
}
