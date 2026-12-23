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

//! Files through the server, as a client sees them: a profile picture uploaded through the one pipeline,
//! attached by users, read by whoever signed in through a signed link, and served so it never runs.

use axum::http::{Method, StatusCode, header};
use serde_json::json;
use tokio::io::AsyncWriteExt;

use crate::site::{Site, site};

/// A tiny PNG: its signature and the start of a header.
pub(crate) const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0";

impl Site {
    /// Uploads a picture through the whole pipeline; returns the file.
    async fn upload_picture(&self, session: &str) -> String {
        let campus = self.campus.to_string();
        let opened = self
            .call(
                Method::POST,
                "/api/v1/files/uploads",
                Some(session),
                &[],
                Some(
                    json!({ "area": "users.picture", "scope": campus, "name": "me.png", "size": PNG.len() }),
                ),
            )
            .await;
        assert_eq!(opened.status, StatusCode::CREATED, "{}", opened.body);
        let upload = opened.body["id"].as_str().unwrap().to_owned();
        let received = self
            .send_bytes(
                Method::PUT,
                &format!("/api/v1/files/uploads/{upload}"),
                session,
                PNG,
            )
            .await;
        assert_eq!(received.status, StatusCode::OK, "{}", received.body);
        let completed = self
            .call(
                Method::POST,
                &format!("/api/v1/files/uploads/{upload}"),
                Some(session),
                &[],
                None,
            )
            .await;
        assert_eq!(completed.status, StatusCode::CREATED, "{}", completed.body);
        assert_eq!(completed.body["media_type"], "image/png");
        completed.body["id"].as_str().unwrap().to_owned()
    }
}

#[tokio::test]
async fn an_upload_takes_content_up_to_the_size_of_its_area_beyond_the_usual_limit_of_a_request() {
    let site = site().await;
    let admin = site.session("admin").await;
    // Content of a test lives for the whole run, as the sender of the site takes it.
    let content = |size: usize| -> &'static [u8] {
        let mut bytes = PNG.to_vec();
        bytes.resize(size, 0);
        Box::leak(bytes.into_boxed_slice())
    };
    let picture = content(3 * 1024 * 1024);
    let opened = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(&admin),
            &[],
            Some(json!({ "area": "users.picture", "scope": site.campus.to_string(), "name": "large.png", "size": picture.len() })),
        )
        .await;
    assert_eq!(opened.status, StatusCode::CREATED, "{}", opened.body);
    let upload = opened.body["id"].as_str().unwrap().to_owned();
    let received = site
        .send_bytes(
            Method::PUT,
            &format!("/api/v1/files/uploads/{upload}"),
            &admin,
            picture,
        )
        .await;
    assert_eq!(
        received.status,
        StatusCode::OK,
        "three megabytes fit an area of five: {}",
        received.body
    );
    let too_large = site
        .send_bytes(
            Method::PUT,
            &format!("/api/v1/files/uploads/{upload}"),
            &admin,
            content(6 * 1024 * 1024),
        )
        .await;
    assert!(
        too_large.status.is_client_error(),
        "beyond its area: {}",
        too_large.status
    );
    site.drop().await;
}

#[tokio::test]
async fn content_is_taken_only_from_the_person_who_opened_the_upload() {
    let site = site().await;
    let admin = site.session("admin").await;
    let opened = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(&admin),
            &[],
            Some(json!({ "area": "users.picture", "scope": site.campus.to_string(), "name": "me.png", "size": PNG.len() })),
        )
        .await;
    let path = format!("/api/v1/files/uploads/{}", opened.body["id"].as_str().unwrap());
    let nobody = site.send_bytes(Method::PUT, &path, "not-a-session", PNG).await;
    assert!(nobody.status.is_client_error(), "{}", nobody.status);
    let longer: &'static [u8] = Box::leak([PNG, PNG].concat().into_boxed_slice());
    let beyond = site.send_bytes(Method::PUT, &path, &admin, longer).await;
    assert_eq!(beyond.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", beyond.body);
    assert_eq!(beyond.body["code"], "files.too_large", "{}", beyond.body);
    let received = site.send_bytes(Method::PUT, &path, &admin, PNG).await;
    assert_eq!(received.status, StatusCode::OK, "{}", received.body);
    site.drop().await;
}

#[tokio::test]
async fn an_upload_whose_connection_is_cut_says_how_far_it_got_and_takes_the_rest() {
    let site = site().await;
    let admin = site.session("admin").await;
    let opened = site
        .call(
            Method::POST,
            "/api/v1/files/uploads",
            Some(&admin),
            &[],
            Some(json!({ "area": "users.picture", "scope": site.campus.to_string(), "name": "me.png", "size": PNG.len() })),
        )
        .await;
    let path = format!("/api/v1/files/uploads/{}", opened.body["id"].as_str().unwrap());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(axum::serve(listener, site.router.clone()).into_future());
    let mut connection = tokio::net::TcpStream::connect(address).await.unwrap();
    let head = format!(
        "PUT {path} HTTP/1.1\r\nhost: example.org\r\ncookie: kampus_session={admin}\r\nx-kampus: 1\r\n\
         content-type: application/octet-stream\r\ncontent-length: {}\r\n\r\n",
        PNG.len()
    );
    connection.write_all(head.as_bytes()).await.unwrap();
    connection.write_all(&PNG[..10]).await.unwrap();
    connection.flush().await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    drop(connection);
    let mut received = 0;
    for _ in 0..50 {
        let upload = site.call(Method::GET, &path, Some(&admin), &[], None).await;
        assert_eq!(upload.status, StatusCode::OK, "{}", upload.body);
        assert_eq!(upload.body["received"], false);
        received = usize::try_from(upload.body["received_bytes"].as_u64().unwrap()).unwrap();
        if received > 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    server.abort();
    assert_eq!(received, 10, "what arrived stays");
    let range = format!("bytes 10-{}/{}", PNG.len() - 1, PNG.len());
    let rest = site.send_range(&path, &admin, &range, &PNG[10..]).await;
    assert_eq!(rest.status, StatusCode::OK, "{}", rest.body);
    assert_eq!(rest.body["received"], true, "{}", rest.body);
    let again = site.send_range(&path, &admin, &range, &PNG[10..]).await;
    assert_eq!(again.status, StatusCode::CONFLICT, "{}", again.body);
    assert_eq!(again.body["code"], "files.upload_offset", "{}", again.body);
    let completed = site.call(Method::POST, &path, Some(&admin), &[], None).await;
    assert_eq!(completed.status, StatusCode::CREATED, "{}", completed.body);
    assert_eq!(completed.body["size"], PNG.len());
    site.drop().await;
}

#[tokio::test]
async fn a_profile_picture_is_uploaded_attached_and_served_through_a_signed_link() {
    let site = site().await;
    let admin = site.session("admin").await;
    let file = site.upload_picture(&admin).await;

    let set = site
        .call(
            Method::PUT,
            "/api/v1/users/me/picture",
            Some(&admin),
            &[],
            Some(json!({ "file": file })),
        )
        .await;
    assert_eq!(set.status, StatusCode::NO_CONTENT, "{}", set.body);
    let (_, learner) = site.learner(&admin, "lea@example.org").await;
    let me = site
        .call(Method::GET, "/api/v1/identity/me", Some(&admin), &[], None)
        .await;
    let admin_account = me.body["id"].as_str().unwrap();
    let picture = site
        .call(
            Method::GET,
            &format!("/api/v1/users/accounts/{admin_account}/picture"),
            Some(&learner),
            &[],
            None,
        )
        .await;
    assert_eq!(picture.body["file"], file.as_str(), "{}", picture.body);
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
    let url = link.body["url"].as_str().unwrap();
    let path = &url[url.find("/api/v1/").unwrap()..];
    let served = site.call(Method::GET, path, None, &[], None).await;
    assert_eq!(served.status, StatusCode::OK);
    assert_eq!(served.headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(served.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert!(
        served.headers[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .contains("sandbox")
    );
    let whole = u64::try_from(PNG.len()).unwrap();
    assert_eq!(served.headers[header::ACCEPT_RANGES], "bytes");
    assert_eq!(served.headers[header::CONTENT_LENGTH], whole.to_string());
    let ranged = async |range: &str| {
        site.call(Method::GET, path, None, &[("range", range)], None)
            .await
    };
    let part = ranged("bytes=1-3").await;
    assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.body, "PNG");
    assert_eq!(part.headers[header::CONTENT_RANGE], format!("bytes 1-3/{whole}"));
    assert_eq!(part.headers[header::CONTENT_LENGTH], "3");
    assert_eq!(part.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    let beyond = ranged("bytes=100-").await;
    assert_eq!(beyond.status, StatusCode::RANGE_NOT_SATISFIABLE);
    assert_eq!(beyond.headers[header::CONTENT_RANGE], format!("bytes */{whole}"));
    let another = [("range", "bytes=1-3"), ("if-range", "\"another\"")];
    let another = site.call(Method::GET, path, None, &another, None).await;
    assert_eq!(
        another.status,
        StatusCode::OK,
        "a reader of something else reads it whole"
    );
    let tampered = site
        .call(
            Method::GET,
            &path.replace("signature=", "signature=x"),
            None,
            &[],
            None,
        )
        .await;
    assert_eq!(tampered.status, StatusCode::NOT_FOUND);
    let removed = site
        .call(
            Method::DELETE,
            "/api/v1/users/me/picture",
            Some(&admin),
            &[],
            None,
        )
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    site.drop().await;
}

#[tokio::test]
async fn deleting_a_course_gives_back_the_room_its_files_took() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let courses = site.context.service::<kampus_courses::Courses>().unwrap();
    let files = site.context.service::<kampus_files::Files>().unwrap();
    let id: kampus_courses::CourseId = serde_json::from_value(json!(course)).unwrap();
    let scope = courses.course(id).await.unwrap().scope;
    let owner = courses.owners(id).await.unwrap()[0];
    files
        .store_for(
            "customise.brand",
            scope,
            owner,
            "logo.png",
            (axum::body::Bytes::from_static(PNG), "image/png"),
        )
        .await
        .unwrap();
    let taken = || async {
        files
            .person_quota(&kampus_access::Actor::Principal(owner), owner)
            .await
            .unwrap()
            .used_bytes
    };
    assert_eq!(taken().await, i64::try_from(PNG.len()).unwrap());
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.course set state = 'deletion_scheduled', deletion_due_at = now() - interval '1 hour'",
        site.db.prefix().schema("courses")
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    assert_eq!(courses.run_due_deletions().await.unwrap(), 1);
    assert_eq!(taken().await, 0);
    site.drop().await;
}
