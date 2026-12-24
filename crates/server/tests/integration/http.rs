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

//! The HTTP layer against PostgreSQL: liveness, readiness before and after the upgrade, request ids and
//! problem details.

use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use kampus_cache::LockToken;
use kampus_common::{PLATFORM_VERSION, Result};
use kampus_db::{Database, Prefix, Upgrader};
use kampus_server::http::{AppState, router};
use kampus_server::wiring::modules::SCHEMAS;
use kampus_server::wiring::ports::Ports;
use tower::ServiceExt;

/// Connects to a fresh installation with a prefix of its own.
async fn installation() -> Database {
    let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
    let simple = uuid::Uuid::now_v7().simple().to_string();
    let prefix: Prefix = format!("h{}_", &simple[simple.len() - 6..]).parse().unwrap();
    Database::connect(&url, prefix, 2).await.unwrap()
}

/// Sends a request and returns the status, the headers and the JSON body.
async fn call(
    db: &Database,
    uri: &str,
    request_id: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
    let mut request = Request::get(uri);
    if let Some(id) = request_id {
        request = request.header("x-request-id", id);
    }
    let files = tempfile::tempdir().unwrap();
    let ports = Ports::for_tests(files.path().to_str().unwrap()).await.unwrap();
    answered(db, ports, request.body(Body::empty()).unwrap()).await
}

/// Sends a request to a process with these ports and returns the status, the headers and the JSON body.
async fn answered(
    db: &Database,
    ports: Ports,
    request: Request<Body>,
) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
    let response = router(
        AppState {
            db: db.clone(),
            modules: SCHEMAS.as_slice(),
            ports,
            trusted_proxies: std::sync::Arc::default(),
        },
        None,
    )
    .oneshot(request)
    .await
    .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, headers, serde_json::from_slice(&bytes).unwrap())
}

/// A cache that is down.
#[derive(Debug)]
struct Down;

/// What a cache that is down answers.
fn down() -> kampus_common::Error {
    kampus_common::Error::unavailable("cache.unavailable")
}

#[async_trait::async_trait]
impl kampus_cache::Cache for Down {
    fn shared(&self) -> bool {
        true
    }

    async fn get(&self, _: &str, _: &str) -> Result<Option<Bytes>> {
        Err(down())
    }

    async fn set(&self, _: &str, _: &str, _: Bytes, _: Duration) -> Result<()> {
        Err(down())
    }

    async fn delete(&self, _: &str, _: &str) -> Result<()> {
        Err(down())
    }

    async fn increment(&self, _: &str, _: &str, _: Duration) -> Result<u64> {
        Err(down())
    }

    async fn try_lock(&self, _: &str, _: &str, _: Duration) -> Result<Option<LockToken>> {
        Err(down())
    }

    async fn unlock(&self, _: &str, _: &str, _: &LockToken) -> Result<bool> {
        Err(down())
    }

    async fn check(&self) -> Result<()> {
        Err(down())
    }
}

#[tokio::test]
async fn a_cache_that_is_down_degrades_the_process_and_does_not_take_it_out() {
    let db = installation().await;
    Upgrader::new(&db, &SCHEMAS, PLATFORM_VERSION)
        .apply(true)
        .await
        .unwrap();
    let files = tempfile::tempdir().unwrap();
    let mut ports = Ports::for_tests(files.path().to_str().unwrap()).await.unwrap();
    ports.cache = std::sync::Arc::new(Down);
    let request = Request::get("/health/ready").body(Body::empty()).unwrap();
    let (status, _, body) = answered(&db, ports, request).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ready");
    assert!(
        body["degraded"][0].as_str().unwrap().starts_with("cache: "),
        "{body}"
    );
}

#[tokio::test]
async fn liveness_answers_with_the_version() {
    let db = installation().await;
    let (status, headers, body) = call(&db, "/health/live", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["version"], PLATFORM_VERSION);
    assert!(headers.contains_key("x-request-id"));
}

#[tokio::test]
async fn readiness_waits_for_the_upgrade() {
    let db = installation().await;
    let (status, _, body) = call(&db, "/health/ready", None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "not_ready");

    Upgrader::new(&db, &SCHEMAS, PLATFORM_VERSION)
        .apply(true)
        .await
        .unwrap();
    let (status, _, body) = call(&db, "/health/ready", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ready");

    for name in kampus_server::wiring::registry::MODULES
        .iter()
        .map(|m| m.name)
        .chain(["db"])
    {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "drop schema if exists {} cascade",
            db.prefix().schema(name)
        )))
        .execute(db.pool())
        .await
        .unwrap();
    }
    db.close().await;
}

#[tokio::test]
async fn unknown_routes_answer_problem_details_with_the_request_id() {
    let db = installation().await;
    let (status, headers, body) = call(&db, "/nowhere", Some("trace-42")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers["content-type"], "application/problem+json");
    assert_eq!(headers["x-request-id"], "trace-42");
    assert_eq!(body["code"], "server.route_not_found");
    assert_eq!(body["request_id"], "trace-42");
}

#[tokio::test]
async fn a_request_id_that_is_not_short_visible_text_is_replaced() {
    let db = installation().await;
    let long = "a".repeat(500);
    for unsafe_id in [long.as_str(), "two words"] {
        let (_, headers, body) = call(&db, "/nowhere", Some(unsafe_id)).await;
        assert_ne!(headers["x-request-id"], unsafe_id);
        assert_eq!(body["request_id"], headers["x-request-id"].to_str().unwrap());
    }
}

#[tokio::test]
async fn a_handler_that_panics_answers_an_internal_error_without_its_message() {
    let answer = kampus_server::http::problems::panicked(Box::new("a secret detail"));
    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["code"], "internal");
    assert!(!body.to_string().contains("secret"));
}
