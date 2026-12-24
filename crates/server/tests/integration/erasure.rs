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
//! What stays of a person in every table of the site once their data is erased, and once what an erasure keeps is
//! purged.

use axum::http::Method;
use kampus_module::PrivacyRun;
use kampus_privacy::Privacy;
use kampus_server::wiring::registry::{EXTERNAL, MODULES};
use serde_json::{Value, json};
use sqlx::Row;

use crate::furnished::{done, furnished};
use crate::site::{Site, site};

/// The columns that name a person for good: the tombstone of their account, the requests about its data, what the audit
/// log says they did and was done to their account, and the queue of progress until it is worked through.
const FOR_GOOD: &[&str] = &[
    "access.principal.id",
    "events.audit_entry.actor",
    "events.audit_entry.object",
    "events.audit_entry.subject",
    "events.event.actor",
    "events.event.object",
    "identity.account.id",
    "identity.account_transition.account_id",
    "privacy.legal_hold.account_id",
    "privacy.request.account_id",
    "privacy.request.requester",
    "progress.course_pending.account_id",
];

/// The columns that name them until what an erasure keeps is purged: the academic record and what it is read with.
const UNTIL_PURGED: &[&str] = &[
    "access.grant.principal_id",
    "activities.exception.account_id",
    "activity_assignment.submission.account_id",
    "enrol.enrolment.account_id",
    "files.principal_quota.principal_id",
    "records.entry.account_id",
    "records.grade.account_id",
    "records.recalculation.account_id",
];

/// The categories of which the site the test starts with holds nothing of the person.
const NOTHING_MADE: &[&str] = &[
    "settings.changes",
    "progress.activity",
    "calendar.entries",
    "privacy.acceptances",
];

/// The columns of the site that hold the id of an account, as `module.table.column`.
async fn naming(site: &Site, account: &str) -> Vec<String> {
    let prefix = site.db.prefix().schema("");
    let prefix = prefix.trim_matches('"');
    let columns = sqlx::query(
        "select table_schema::text as s, table_name::text as t, column_name::text as c
         from information_schema.columns where data_type = 'uuid' and starts_with(table_schema, $1)
         order by table_schema, table_name, column_name",
    )
    .bind(prefix)
    .fetch_all(site.db.pool())
    .await
    .unwrap();
    let mut found = Vec::new();
    for column in &columns {
        let (schema, table, name): (String, String, String) =
            (column.get("s"), column.get("t"), column.get("c"));
        let named: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select exists (select 1 from \"{schema}\".\"{table}\" where \"{name}\" = '{account}')"
        )))
        .fetch_one(site.db.pool())
        .await
        .unwrap();
        if named {
            found.push(format!("{}.{table}.{name}", schema.trim_start_matches(prefix)));
        }
    }
    found
}

#[tokio::test]
async fn nothing_names_a_person_once_erased_and_purged_but_their_tombstone_and_the_audit_log() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ids = furnished(&site, &admin).await;
    let account = &ids["account"];
    done(
        &site,
        &admin,
        Method::POST,
        &format!("/privacy/holds/{}/release", ids["holds"]),
        None,
    )
    .await;
    done(
        &site,
        &admin,
        Method::POST,
        &format!("/privacy/requests/{}/decision", ids["requests"]),
        Some(json!({ "approve": true })),
    )
    .await;
    let privacy = site.context.service::<Privacy>().unwrap();
    while privacy.run(&site.context).await.unwrap() > 0 {}
    let named = naming(&site, account).await;
    assert!(
        named.contains(&"identity.account.id".to_owned()),
        "a tombstone stays"
    );
    let left: Vec<_> = named
        .iter()
        .filter(|c| !FOR_GOOD.contains(&c.as_str()) && !UNTIL_PURGED.contains(&c.as_str()))
        .collect();
    assert!(left.is_empty(), "erased and still there: {left:?}");

    for handler in MODULES.iter().flat_map(|m| m.privacy_handlers) {
        (handler.erase)(PrivacyRun {
            category: handler.code,
            account: account.parse().unwrap(),
            services: &site.context,
            purge: true,
        })
        .await
        .unwrap();
    }
    let named = naming(&site, account).await;
    let left: Vec<_> = named.iter().filter(|c| !FOR_GOOD.contains(&c.as_str())).collect();
    assert!(left.is_empty(), "purged and still there: {left:?}");
    site.drop().await;
}

#[tokio::test]
async fn an_export_answers_for_every_data_category_of_the_build() {
    let site = site().await;
    let admin = site.session("admin").await;
    let ids = furnished(&site, &admin).await;
    let mut empty = Vec::new();
    let categories = MODULES
        .iter()
        .flat_map(|m| m.privacy_handlers.iter().map(move |handler| (m, handler)));
    for (module, handler) in categories {
        let data = (handler.export)(PrivacyRun {
            category: handler.code,
            account: ids["account"].parse().unwrap(),
            services: &site.context,
            purge: false,
        })
        .await
        .unwrap_or_else(|error| panic!("{}: {error}", handler.code));
        let held = match &data {
            Value::Object(parts) => parts
                .values()
                .any(|p| !matches!(p, Value::Null) && *p != json!([]) && *p != json!({})),
            Value::Array(items) => !items.is_empty(),
            _ => false,
        };
        if !held && !EXTERNAL.contains(&module.manifest.package) {
            empty.push(handler.code);
        }
    }
    assert_eq!(
        empty, NOTHING_MADE,
        "a category that answers nothing of what the person did"
    );
    site.drop().await;
}
