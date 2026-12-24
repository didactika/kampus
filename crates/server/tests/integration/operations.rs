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

//! What administration sees of what happens behind the campus: the audit log, the reactions that failed and the
//! background work, with what may be done about each.

use axum::http::{Method, StatusCode};
use kampus_access::ScopeKind;
use kampus_tasks::Tasks;
use serde_json::{Value, json};

use crate::furnished::done;
use crate::site::{Site, site};

/// The entries of the audit log somebody reads of a scope, as the type and the actor of each.
async fn audit(site: &Site, session: &str, scope: &str, query: &str) -> Vec<Value> {
    let path = format!("/events/scopes/{scope}/audit{query}");
    let page = done(site, session, Method::GET, &path, None).await;
    page["items"].as_array().unwrap().clone()
}

/// The code a request is refused with.
async fn refused(site: &Site, session: &str, method: Method, path: &str) -> (StatusCode, String) {
    let answer = site
        .call(
            method,
            &format!("/api/v1{path}"),
            Some(session),
            &[("if-match", "\"1\"")],
            Some(json!({})),
        )
        .await;
    (answer.status, answer.code().to_owned())
}

#[tokio::test]
async fn the_audit_log_is_read_where_someone_may_see_it_with_filters() {
    let site = site().await;
    let admin = site.session("admin").await;
    let campus = site.campus.to_string();
    let (_, course) = site.course(&admin).await;
    let (account, lea) = site.learner(&admin, "lea@example.org").await;
    site.enrol(&admin, &course, &account, "teacher").await;
    let read = done(
        &site,
        &admin,
        Method::GET,
        &format!("/courses/courses/{course}"),
        None,
    )
    .await;
    let scope = read["scope"].as_str().unwrap().to_owned();

    let everything = audit(&site, &admin, &campus, "?limit=200").await;
    assert!(
        everything.iter().any(|e| e["code"] == "identity.account_invited"),
        "{everything:?}"
    );
    let times: Vec<&str> = everything.iter().map(|e| e["at"].as_str().unwrap()).collect();
    assert!(times.is_sorted_by(|a, b| a >= b), "newest first: {times:?}");
    let grants = audit(&site, &admin, &campus, "?code=access.grant_created").await;
    assert!(!grants.is_empty() && grants.iter().all(|e| e["code"] == "access.grant_created"));
    let given = grants
        .iter()
        .find(|e| e["subject"] == account.as_str())
        .expect("a role given says to whom");
    assert_eq!(given["involved"]["principal"], account.as_str());
    assert!(given["involved"]["role"].is_string(), "and which one: {given:?}");
    let about = audit(&site, &admin, &campus, &format!("?limit=200&person={account}")).await;
    assert!(
        about.contains(given),
        "what was done to a person is found by them"
    );
    assert!(
        about
            .iter()
            .all(|e| [&e["actor"], &e["subject"], &e["object"]].contains(&&json!(account))),
        "{about:?}"
    );
    let ancient = audit(&site, &admin, &campus, "?until=2020-01-01T00:00:00Z").await;
    assert_eq!(ancient, Vec::<Value>::new());

    let first = done(
        &site,
        &admin,
        Method::GET,
        &format!("/events/scopes/{campus}/audit?limit=1"),
        None,
    )
    .await;
    let next = first["next"].as_str().expect("there is more");
    let second = audit(&site, &admin, &campus, &format!("?limit=1&after={next}")).await;
    assert_eq!(second, everything[1..2]);

    let theirs = audit(&site, &lea, &scope, "").await;
    assert!(!theirs.is_empty(), "a teacher sees what happened in the course");
    assert!(theirs.iter().all(|e| e["scope"] == scope.as_str()), "{theirs:?}");
    let types = done(
        &site,
        &lea,
        Method::GET,
        &format!("/events/scopes/{scope}/audited-types"),
        None,
    )
    .await;
    assert!(
        types
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["code"] == "access.grant_created")
    );
    let above = refused(
        &site,
        &lea,
        Method::GET,
        &format!("/events/scopes/{campus}/audit"),
    )
    .await;
    assert_eq!(above.0, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn the_reactions_that_failed_are_listed_and_done_again() {
    let site = site().await;
    let admin = site.session("admin").await;
    site.course(&admin).await;
    site.deliver_events().await;
    let none = done(&site, &admin, Method::GET, "/events/deliveries", None).await;
    assert_eq!(none["items"], json!([]), "nothing failed");

    // As if the listeners had run out of attempts.
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.\"delivery\" set state = 'dead', last_error = 'testing.refused'",
        site.db.prefix().schema("events")
    )))
    .execute(site.db.pool())
    .await
    .unwrap();
    let failed = done(&site, &admin, Method::GET, "/events/deliveries?limit=1", None).await;
    let one = &failed["items"][0];
    assert_eq!(
        (
            one["state"].as_str(),
            one["last_error"].as_str(),
            one["paused"].as_bool()
        ),
        (Some("dead"), Some("testing.refused"), Some(false)),
        "{one}"
    );
    assert!(failed["next"].is_string(), "{failed}");
    let path = format!(
        "/events/deliveries/{}/{}/retry",
        one["listener_id"].as_str().unwrap(),
        one["event"].as_str().unwrap()
    );
    let again = done(&site, &admin, Method::POST, &path, None).await;
    assert_eq!(again["deliveries"], 1);
    assert_eq!(
        refused(&site, &admin, Method::POST, &path).await,
        (StatusCode::CONFLICT, "events.delivery_not_dead".to_owned())
    );
    let unknown = uuid::Uuid::now_v7();
    let nowhere = format!("/events/deliveries/{unknown}/{unknown}/retry");
    assert_eq!(
        refused(&site, &admin, Method::POST, &nowhere).await,
        (StatusCode::NOT_FOUND, "events.delivery_not_found".to_owned())
    );
    let rest = done(&site, &admin, Method::POST, "/events/deliveries/retry", None).await;
    assert!(rest["deliveries"].as_u64().unwrap() > 0, "{rest}");
    let left = done(&site, &admin, Method::GET, "/events/deliveries", None).await;
    assert_eq!(left["items"], json!([]));
    let told = audit(
        &site,
        &admin,
        &site.campus.to_string(),
        "?code=events.deliveries_retried",
    )
    .await;
    assert_eq!(told.len(), 2, "each time is told, with who did it: {told:?}");
    assert!(told[0]["actor"].is_string());
    site.drop().await;
}

#[tokio::test]
async fn the_background_work_is_followed_repeated_and_stopped() {
    let site = site().await;
    let admin = site.session("admin").await;
    let tasks = Tasks::new(site.db.clone());
    let job = tasks
        .enqueue("files.purge", &json!({ "secret": "no" }), None)
        .await
        .unwrap();

    let waiting = done(
        &site,
        &admin,
        Method::GET,
        "/tasks/jobs?type=files.purge&state=queued",
        None,
    )
    .await;
    assert_eq!(waiting["items"][0]["id"], json!(job));
    assert!(
        waiting["items"][0].get("payload").is_none(),
        "what a job carries is never told"
    );
    let types = done(&site, &admin, Method::GET, "/tasks/job-types", None).await;
    assert!(
        types
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["code"] == "files.purge" && t["module"] == "files")
    );

    assert_eq!(
        refused(&site, &admin, Method::POST, &format!("/tasks/jobs/{job}/retry")).await,
        (StatusCode::CONFLICT, "tasks.job_not_failed".to_owned())
    );
    let stopped = done(
        &site,
        &admin,
        Method::POST,
        &format!("/tasks/jobs/{job}/cancel"),
        None,
    )
    .await;
    assert_eq!(stopped["state"], "cancelled");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "update {}.\"job\" set state = 'failed', last_error = 'testing.refused' where id = $1",
        site.db.prefix().schema("tasks")
    )))
    .bind(job.as_uuid())
    .execute(site.db.pool())
    .await
    .unwrap();
    let again = done(
        &site,
        &admin,
        Method::POST,
        &format!("/tasks/jobs/{job}/retry"),
        None,
    )
    .await;
    assert_eq!(
        (again["state"].as_str(), again["attempts"].as_i64()),
        (Some("queued"), Some(0))
    );
    let detail = done(&site, &admin, Method::GET, &format!("/tasks/jobs/{job}"), None).await;
    assert_eq!((&detail["id"], &detail["runs"]), (&json!(job), &json!([])));
    let campus = site.campus.to_string();
    for code in ["tasks.job_cancelled", "tasks.job_retried"] {
        let told = audit(&site, &admin, &campus, &format!("?code={code}")).await;
        assert_eq!(told.len(), 1, "{code}");
    }
    site.drop().await;
}

#[tokio::test]
async fn what_repeats_is_changed_by_whoever_read_it_as_it_is_and_done_at_once() {
    let site = site().await;
    let admin = site.session("admin").await;
    let schedules = done(&site, &admin, Method::GET, "/tasks/schedules", None).await;
    let purge = schedules
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["type_code"] == "files.purge")
        .unwrap()
        .clone();
    let path = format!("/tasks/schedules/{}", purge["id"].as_str().unwrap());
    let change = json!({ "cron": "15 2 * * 1", "time_zone": "Europe/Madrid" });
    let changed = done(&site, &admin, Method::PATCH, &path, Some(change)).await;
    assert_eq!(
        (
            &changed["cron"],
            &changed["time_zone"],
            &changed["enabled"],
            &changed["version"]
        ),
        (
            &json!("15 2 * * 1"),
            &json!("Europe/Madrid"),
            &json!(true),
            &json!(2)
        )
    );
    assert_eq!(
        refused(&site, &admin, Method::PATCH, &path).await,
        (
            StatusCode::PRECONDITION_FAILED,
            "tasks.schedule_changed".to_owned()
        )
    );
    let wrong = site
        .call(
            Method::PATCH,
            &format!("/api/v1{path}"),
            Some(&admin),
            &[("if-match", "\"2\"")],
            Some(json!({ "cron": "every day" })),
        )
        .await;
    assert_eq!(wrong.code(), "tasks.cron_invalid", "{}", wrong.body);
    assert!(
        wrong.body.to_string().contains("\"field\":\"cron\""),
        "{}",
        wrong.body
    );
    let run = done(&site, &admin, Method::POST, &format!("{path}/run"), None).await;
    assert_eq!(
        (run["type_code"].as_str(), run["state"].as_str()),
        (Some("files.purge"), Some("queued"))
    );
    let told = audit(
        &site,
        &admin,
        &site.campus.to_string(),
        "?code=tasks.schedule_changed",
    )
    .await;
    assert_eq!(told.len(), 1);
    site.drop().await;
}

#[tokio::test]
async fn what_every_campus_shares_is_managed_by_whoever_administers_them_all() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, lea) = site.learner(&admin, "lea@example.org").await;
    let shared = [
        "/events/deliveries",
        "/tasks/jobs",
        "/tasks/schedules",
        "/tasks/job-types",
    ];
    for path in shared {
        assert_eq!(
            refused(&site, &lea, Method::GET, path).await.0,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
    let access = site.context.service::<kampus_access::Access>().unwrap();
    let platform = access.platform().await.unwrap().unwrap();
    access.create_scope(platform, ScopeKind::Campus).await.unwrap();
    for path in shared {
        assert_eq!(
            refused(&site, &admin, Method::GET, path).await.0,
            StatusCode::FORBIDDEN,
            "{path}: with another campus, administering one is not enough"
        );
    }
    assert!(
        !audit(&site, &admin, &site.campus.to_string(), "")
            .await
            .is_empty(),
        "what happened in a campus stays readable there"
    );
    site.drop().await;
}
