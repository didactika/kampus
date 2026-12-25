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

//! The reports of a campus through the server: who has not been in, the accounts and the enrolments of each month, and
//! what the files of each course take.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::reports::named;
use crate::site::{Site, site};

/// Reads a report of the campus.
async fn read(site: &Site, session: &str, code: &str, query: &str) -> Value {
    let path = format!("/reports/scopes/{}/reports/{code}?{query}", site.campus);
    site.done(session, Method::GET, &path, None).await
}

/// Runs a statement on the tables of a module.
async fn change(site: &Site, module: &str, statement: &str) {
    let schema = site.db.prefix().schema(module);
    sqlx::raw_sql(sqlx::AssertSqlSafe(statement.replace("{schema}", &schema)))
        .execute(site.db.pool())
        .await
        .unwrap();
}

/// The names of the people of a report.
fn names(read: &Value) -> Vec<&str> {
    let rows = read["rows"].as_array().unwrap();
    rows.iter().map(|row| row[0]["name"].as_str().unwrap()).collect()
}

/// The numbers of each row after its first cell, with the day of that one.
fn months(read: &Value) -> Vec<(&str, Vec<i64>)> {
    let rows = read["rows"].as_array().unwrap();
    rows.iter()
        .map(|row| {
            let cells = row.as_array().unwrap();
            let numbers = cells[1..].iter().map(|cell| cell["number"].as_i64().unwrap());
            (cells[0]["day"].as_str().unwrap(), numbers.collect())
        })
        .collect()
}

#[tokio::test]
async fn who_has_not_been_in_is_told_the_longest_away_first() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (ana, _) = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
    let (oscar, _) = named(&site, &admin, &course, "two@example.org", "Óscar Núñez").await;
    let (zoe, by_zoe) = named(&site, &admin, &course, "three@example.org", "Zoë Ana").await;
    for (account, days) in [(&ana, 40), (&oscar, 90)] {
        let away = format!(
            "update {{schema}}.account set last_seen_at = now() - interval '{days} days',
                 created_at = now() - interval '100 days' where id = '{account}'"
        );
        change(&site, "identity", &away).await;
    }
    let never = format!(
        "update {{schema}}.account set last_seen_at = null, created_at = now() - interval '60 days' where id = '{zoe}'"
    );
    change(&site, "identity", &never).await;
    let away = read(&site, &admin, "users.absent", "").await;
    assert_eq!(names(&away), ["Óscar Núñez", "Zoë Ana", "Ana Pérez"], "{away}");
    assert_eq!(away["rows"][1][1]["kind"], "none_since");
    assert_eq!(away["total"], 3);
    let longer = read(&site, &admin, "users.absent", "days=50").await;
    assert_eq!(names(&longer), ["Óscar Núñez", "Zoë Ana"]);
    let found = read(&site, &admin, "users.absent", "search=ANA").await;
    assert_eq!(names(&found), ["Zoë Ana", "Ana Pérez"]);
    let first = read(&site, &admin, "users.absent", "limit=2").await;
    let next = first["next"].as_str().unwrap();
    let rest = read(&site, &admin, "users.absent", &format!("limit=2&after={next}")).await;
    assert_eq!((names(&rest), &rest["next"]), (vec!["Ana Pérez"], &Value::Null));

    let refused = format!("/api/v1/reports/scopes/{}/reports/users.absent", site.campus);
    let refused = site.call(Method::GET, &refused, Some(&by_zoe), &[], None).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    site.drop().await;
}

#[tokio::test]
async fn accounts_and_enrolments_are_counted_in_the_months_of_the_campus() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let (ana, _) = named(&site, &admin, &course, "one@example.org", "Ana Pérez").await;
    let (oscar, _) = named(&site, &admin, &course, "two@example.org", "Óscar Núñez").await;
    let zone = format!("/api/v1/settings/scopes/{}/customise.time_zone", site.campus);
    let zone = site
        .call(
            Method::PUT,
            &zone,
            Some(&admin),
            &[("if-match", "\"0\"")],
            Some(json!({ "value": "Europe/Madrid" })),
        )
        .await;
    assert!(zone.status.is_success(), "{}", zone.body);
    change(
        &site,
        "identity",
        "update {schema}.account set created_at = '2026-01-10T10:00:00Z'",
    )
    .await;
    for (module, table, column, account) in [
        ("identity", "account", "id", &ana),
        ("enrol", "enrolment", "account_id", &ana),
        ("enrol", "enrolment", "account_id", &oscar),
    ] {
        let at = if account == &ana {
            // Already the first of April in Madrid.
            "2026-03-31T22:30:00Z"
        } else {
            "2026-02-10T10:00:00Z"
        };
        let moved = format!("update {{schema}}.{table} set created_at = '{at}' where {column} = '{account}'");
        change(&site, module, &moved).await;
    }
    let accounts = read(&site, &admin, "users.monthly", "to=2026-04-30").await;
    assert_eq!(
        months(&accounts),
        [
            ("2026-04-01", vec![1, 3]),
            ("2026-03-01", vec![0, 2]),
            ("2026-02-01", vec![0, 2]),
            ("2026-01-01", vec![2, 2]),
        ],
        "a month without any is told too"
    );
    let late = read(&site, &admin, "users.monthly", "from=2026-04-12&to=2026-04-13").await;
    assert_eq!(
        months(&late),
        [("2026-04-01", vec![1, 3])],
        "the total counts those made before"
    );
    let first = read(&site, &admin, "users.monthly", "to=2026-04-30&limit=3").await;
    let next = first["next"].as_str().unwrap();
    let rest = format!("to=2026-04-30&limit=3&after={next}");
    let rest = read(&site, &admin, "users.monthly", &rest).await;
    assert_eq!(months(&rest), [("2026-01-01", vec![2, 2])]);
    assert_eq!(rest["next"], Value::Null);

    let enrolments = read(&site, &admin, "enrol.monthly", "to=2026-04-30").await;
    assert_eq!(
        months(&enrolments),
        [
            ("2026-04-01", vec![1, 1, 1]),
            ("2026-03-01", vec![0, 0, 0]),
            ("2026-02-01", vec![1, 1, 1]),
        ]
    );
    let some = read(&site, &admin, "enrol.monthly", "to=2026-02-15").await;
    assert_eq!(months(&some), [("2026-02-01", vec![1, 1, 1])]);
    site.drop().await;
}

#[tokio::test]
async fn what_the_files_of_each_course_take_is_told_the_largest_first() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (category, course) = site.open_course(&admin).await;
    let none = read(&site, &admin, "courses.storage", "").await;
    assert_eq!(none["rows"], json!([]), "a course without files is not there");
    let first = site
        .done(&admin, Method::GET, &format!("/courses/courses/{course}"), None)
        .await;
    let place = format!("/courses/categories/{category}/courses");
    let second = json!({ "short_name": "CHE101", "full_name": "Chemistry I" });
    let second = site.done(&admin, Method::POST, &place, Some(second)).await;
    for (course, limit, used) in [(&first, "null", 2_048), (&second, "10240", 4_096)] {
        let scope = course["scope"].as_str().unwrap();
        let taken = format!(
            "insert into {{schema}}.quota (scope_id, limit_bytes, used_bytes) values ('{scope}', {limit}, {used})
             on conflict (scope_id) do update set limit_bytes = excluded.limit_bytes, used_bytes = excluded.used_bytes"
        );
        change(&site, "files", &taken).await;
    }
    let row = |course: &Value, name: &str, used: i64, limit: Value| {
        json!([
            { "kind": "course", "course": course["id"], "title": name },
            { "kind": "bytes", "bytes": used },
            limit,
        ])
    };
    let chemistry = row(
        &second,
        "Chemistry I",
        4_096,
        json!({ "kind": "bytes", "bytes": 10_240 }),
    );
    let physics = row(&first, "Physics I", 2_048, json!({ "kind": "empty" }));
    let all = read(&site, &admin, "courses.storage", "").await;
    assert_eq!(all["rows"], json!([chemistry, physics]));
    let found = read(&site, &admin, "courses.storage", "search=PHYS").await;
    assert_eq!(found["rows"], json!([physics]));
    let one = read(&site, &admin, "courses.storage", "limit=1").await;
    let next = format!("limit=1&after={}", one["next"].as_str().unwrap());
    let rest = read(&site, &admin, "courses.storage", &next).await;
    assert_eq!((&rest["rows"], &rest["next"]), (&json!([physics]), &Value::Null));
    site.drop().await;
}

#[tokio::test]
async fn a_token_reads_the_reports_of_the_permission_it_carries_and_no_other() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.open_course(&admin).await;
    let read = format!("/courses/courses/{course}");
    let read = site.done(&admin, Method::GET, &read, None).await;
    let course = read["scope"].as_str().unwrap().to_owned();
    let campus = site.campus.to_string();
    let carried = [
        ("files.quota.manage", &campus),
        ("activities.visits.view", &course),
        ("courses.course.view", &course),
    ];
    let carried = carried.map(|(permission, scope)| json!({ "permission": permission, "scope": scope }));
    let made = site
        .done(
            &admin,
            Method::POST,
            "/identity/me/tokens",
            Some(json!({ "name": "reader", "scopes": carried })),
        )
        .await;
    let bearer = format!("Bearer {}", made["token"].as_str().unwrap());
    let ask = async |method: Method, path: &str| {
        let uri = format!("/api/v1/reports/scopes/{path}");
        let body = (method == Method::POST).then(|| json!({}));
        site.call(method, &uri, None, &[("authorization", &bearer)], body)
            .await
    };
    let codes = |offered: &Value| -> Vec<String> {
        let reports = offered["reports"]
            .as_array()
            .unwrap_or_else(|| panic!("{offered}"));
        reports
            .iter()
            .map(|r| r["code"].as_str().unwrap().to_owned())
            .collect()
    };
    let there = ask(Method::GET, &format!("{campus}/reports")).await;
    assert_eq!(codes(&there.body), ["courses.storage"]);
    assert_eq!(there.body["exports"], false);
    let there = ask(Method::GET, &format!("{course}/reports")).await;
    assert_eq!(codes(&there.body), ["activities.visits", "activities.absent"]);
    for (path, status) in [
        (format!("{campus}/reports/courses.storage"), StatusCode::OK),
        (format!("{campus}/reports/users.absent"), StatusCode::FORBIDDEN),
        (format!("{course}/reports/activities.visits"), StatusCode::OK),
        (
            format!("{course}/reports/progress.completion"),
            StatusCode::FORBIDDEN,
        ),
        (format!("{campus}/exports"), StatusCode::FORBIDDEN),
    ] {
        assert_eq!(ask(Method::GET, &path).await.status, status, "{path}");
    }
    let taken = ask(Method::POST, &format!("{campus}/reports/courses.storage/exports")).await;
    assert_eq!(taken.status, StatusCode::FORBIDDEN);
    site.drop().await;
}
