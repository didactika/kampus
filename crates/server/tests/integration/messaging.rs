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

//! The people of messaging through the API: whom a person may write to, and the names of those they share a
//! conversation with.

use axum::http::{Method, StatusCode};
use kampus_settings::Settings;
use serde_json::{Value, json};

use crate::site::{PASSWORD, Site, site};

/// Gives the person of a session a given name.
async fn name(site: &Site, session: &str, given: &str) {
    let saved = site
        .call(
            Method::PUT,
            "/api/v1/users/me/profile",
            Some(session),
            &[("if-match", "\"0\"")],
            Some(json!({ "given_name": given })),
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
}

/// Invites a person who accepts and never signs in; returns the account.
async fn joined(site: &Site, admin: &str, email: &str) -> String {
    let invited = site
        .call(
            Method::POST,
            &format!("/api/v1/identity/campuses/{}/accounts", site.campus),
            Some(admin),
            &[],
            Some(json!({ "email": email })),
        )
        .await;
    assert_eq!(invited.status, StatusCode::CREATED, "{}", invited.body);
    let accepted = site
        .call(
            Method::POST,
            "/api/v1/identity/auth/invitations/accept",
            None,
            &[],
            Some(json!({ "token": site.token_sent_to(email), "password": PASSWORD })),
        )
        .await;
    assert!(accepted.status.is_success(), "{}", accepted.body);
    invited.body["id"].as_str().unwrap().to_owned()
}

/// A list that names nobody.
const NOBODY: [&str; 0] = [];

/// The names a list of people tells, in its order.
fn names(body: &Value) -> Vec<&str> {
    body.as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect()
}

/// The people a session may write to whose name holds some words.
async fn recipients(site: &Site, session: &str, words: &str) -> Value {
    let found = site
        .call(
            Method::GET,
            &format!("/api/v1/notify/recipients?q={words}"),
            Some(session),
            &[],
            None,
        )
        .await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.body);
    found.body
}

/// Copies a learner of a course as many times as asked: people with accounts, no names and enrolments of their own,
/// whose ids come before those of everyone else.
pub(crate) async fn crowd(site: &Site, account: &str, many: u32) {
    let schema = |module: &str| site.db.prefix().schema(module);
    let copies = |table: String, key: &str, ids: &str, wanted: &str| {
        format!(
            "insert into {table} select (jsonb_populate_record(null::{table}, to_jsonb(x) || {ids})).*
             from {table} x, generate_series(1, {many}) i where x.{key} = {wanted};"
        )
    };
    let id = |kind: u8| format!("('00000000-0000-4000-8000-{kind:04}' || lpad(to_hex(i), 8, '0'))");
    let account = format!("'{account}'");
    let accounts = format!("{}.account", schema("identity"));
    let own_scope = format!("(select scope_id from {accounts} where id = {account})");
    let statements = [
        copies(
            format!("{}.scope", schema("access")),
            "id",
            &format!("jsonb_build_object('id', {})", id(1)),
            &own_scope,
        ),
        copies(
            format!("{}.principal", schema("access")),
            "id",
            &format!("jsonb_build_object('id', {})", id(2)),
            &account,
        ),
        copies(
            accounts,
            "id",
            &format!(
                "jsonb_build_object('id', {}, 'scope_id', {}, 'username', 'crowd' || i, 'email', 'crowd' || i || '@example.org')",
                id(2),
                id(1)
            ),
            &account,
        ),
        copies(
            format!("{}.enrolment", schema("enrol")),
            "account_id",
            &format!("jsonb_build_object('id', {}, 'account_id', {})", id(3), id(2)),
            &account,
        ),
    ];
    sqlx::raw_sql(sqlx::AssertSqlSafe(statements.concat()))
        .execute(site.db.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_person_is_found_by_name_however_many_share_a_course_with_whoever_looks() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let (zoe_id, zoe) = site.learner(&admin, "zoe@example.org").await;
    name(&site, &zoe, "Zoe").await;
    for account in [&lea_id, &zoe_id] {
        site.enrol(&admin, &course, account, "learner").await;
    }
    let (paz_id, paz) = site.learner(&admin, "paz@example.org").await;
    name(&site, &paz, "Paz Núñez Íñigo").await;
    site.enrol(&admin, &course, &paz_id, "learner").await;
    crowd(&site, &zoe_id, 2100).await;
    for words in ["nunez%20paz", "INIGO", "n%C3%BA%C3%B1ez"] {
        assert_eq!(
            names(&recipients(&site, &lea, words).await),
            ["Paz Núñez Íñigo"],
            "{words}: in any order, whatever the case and the accents"
        );
    }
    assert_eq!(names(&recipients(&site, &lea, "zoe").await), ["Zoe"]);
    assert_eq!(names(&recipients(&site, &lea, "crowd2099").await), ["crowd2099"]);
    assert_eq!(recipients(&site, &lea, "").await.as_array().unwrap().len(), 20);
    site.drop().await;
}

#[tokio::test]
#[allow(clippy::too_many_lines, reason = "one scenario told from start to end")]
async fn a_person_finds_whom_they_may_write_to_and_reads_the_names_of_those_they_talk_with() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let (max_id, max) = site.learner(&admin, "max@example.org").await;
    let (zoe_id, zoe) = site.learner(&admin, "zoe@example.org").await;
    let nameless_id = joined(&site, &admin, "ghost@example.org").await;
    name(&site, &lea, "Lea").await;
    name(&site, &max, "Max").await;
    name(&site, &zoe, "Zoe").await;
    for account in [&lea_id, &max_id, &nameless_id] {
        site.enrol(&admin, &course, account, "learner").await;
    }

    // A campus keeps messages to courses unless it says otherwise: Lea reaches who shares one with her.
    let offered = recipients(&site, &lea, "").await;
    assert_eq!(
        names(&offered),
        ["", "Max"],
        "who shares her course, by name; someone with no name and no username shows none, never an email"
    );
    assert_eq!(names(&recipients(&site, &lea, "ma").await), ["Max"]);
    assert_eq!(names(&recipients(&site, &lea, "zoe").await), NOBODY);

    // Whoever may write to anyone finds people of the campus by name, once something is typed.
    assert_eq!(names(&recipients(&site, &admin, "").await), NOBODY);
    assert_eq!(names(&recipients(&site, &admin, "zo").await), ["Zoe"]);

    // Names are told only of those one shares a conversation with.
    let opened = site
        .call(
            Method::POST,
            "/api/v1/notify/conversations",
            Some(&lea),
            &[],
            Some(json!({ "kind": "direct", "account": max_id })),
        )
        .await;
    assert_eq!(opened.status, StatusCode::CREATED, "{}", opened.body);
    let told = site
        .call(
            Method::GET,
            &format!("/api/v1/notify/people?accounts={max_id},{zoe_id},{lea_id}"),
            Some(&lea),
            &[],
            None,
        )
        .await;
    assert_eq!(told.status, StatusCode::OK, "{}", told.body);
    assert_eq!(
        names(&told.body),
        ["Lea", "Max"],
        "not Zoe, whom she shares nothing with"
    );

    // A block takes a person out of the people the other may write to, either way.
    let blocked = site
        .call(
            Method::PUT,
            &format!("/api/v1/notify/blocks/{lea_id}"),
            Some(&max),
            &[],
            None,
        )
        .await;
    assert_eq!(blocked.status, StatusCode::NO_CONTENT, "{}", blocked.body);
    assert_eq!(names(&recipients(&site, &lea, "").await), [""]);

    // A campus that lets everyone write to everyone lets Lea find Zoe; one that turns messages off, nobody.
    let settings = site.context.service::<Settings>().unwrap();
    let campus = site.campus;
    settings
        .set_as_operator("notify.messaging", campus, Some(json!("campus")), false)
        .await
        .unwrap();
    assert_eq!(names(&recipients(&site, &lea, "zo").await), ["Zoe"]);
    assert_eq!(
        names(&recipients(&site, &lea, "ma").await),
        NOBODY,
        "the block still stands"
    );
    settings
        .set_as_operator("notify.messaging", campus, Some(json!("nobody")), false)
        .await
        .unwrap();
    assert_eq!(names(&recipients(&site, &lea, "zo").await), NOBODY);
    assert_eq!(names(&recipients(&site, &lea, "").await), NOBODY);
    site.drop().await;
}

#[tokio::test]
async fn the_inbox_tells_how_many_conversations_wait_to_be_read_and_leaves_the_muted_out() {
    let site = site().await;
    let admin = site.session("admin").await;
    let (_, course) = site.course(&admin).await;
    let (lea_id, lea) = site.learner(&admin, "lea@example.org").await;
    let (max_id, max) = site.learner(&admin, "max@example.org").await;
    for account in [&lea_id, &max_id] {
        site.enrol(&admin, &course, account, "learner").await;
    }
    let waiting = async |session: &str| {
        site.done(session, Method::GET, "/notify/inbox?limit=1", None)
            .await["unread_conversations"]
            .clone()
    };
    assert_eq!(waiting(&lea).await, 0);
    let opened = json!({ "kind": "direct", "account": lea_id });
    let opened = site
        .done(&max, Method::POST, "/notify/conversations", Some(opened))
        .await;
    let conversation = format!("/notify/conversations/{}", opened["id"].as_str().unwrap());
    for text in ["Hello", "Are you there?"] {
        let messages = format!("{conversation}/messages");
        site.done(&max, Method::POST, &messages, Some(json!({ "body": text })))
            .await;
    }
    assert_eq!(
        waiting(&lea).await,
        1,
        "two messages of one conversation count once"
    );
    assert_eq!(
        waiting(&max).await,
        0,
        "what a person writes does not wait for them"
    );
    let mute = format!("{conversation}/mute");
    site.done(&lea, Method::PUT, &mute, Some(json!({ "muted": true })))
        .await;
    assert_eq!(waiting(&lea).await, 0);
    site.done(&lea, Method::PUT, &mute, Some(json!({ "muted": false })))
        .await;
    assert_eq!(waiting(&lea).await, 1);
    site.done(&lea, Method::POST, &format!("{conversation}/read"), None)
        .await;
    assert_eq!(waiting(&lea).await, 0);
    site.drop().await;
}
