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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the tests of a forum do again and again.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::support::site::{Answer, Course, Person, Site};

/// The type.
pub(crate) const TYPE: &str = "activity_forum";

/// Adds a forum to a course.
pub(crate) async fn forum(site: &Site, course: &Course, settings: Value) -> String {
    site.add(course, TYPE, "Doubts", settings).await.ok().id()
}

/// People of a course who learn in it.
pub(crate) async fn learners<const N: usize>(site: &Site, course: &Course, names: [&str; N]) -> [Person; N] {
    let mut people = Vec::new();
    for name in names {
        people.push(site.person(name).await);
    }
    site.enrol(course, "learner", &people.iter().collect::<Vec<_>>())
        .await;
    people.try_into().unwrap_or_else(|_| panic!("as many as names"))
}

/// The path of a forum, with something after it.
pub(crate) fn at(module: &str, rest: &str) -> String {
    format!("/activity_forum/forums/{module}{rest}")
}

/// The path of a discussion, with something after it.
pub(crate) fn of(discussion: &str, rest: &str) -> String {
    format!("/activity_forum/discussions/{discussion}{rest}")
}

/// Reads a forum with a session.
pub(crate) async fn read(site: &Site, module: &str, session: &str) -> Value {
    site.get(session, &at(module, "")).await.ok().body
}

/// The discussions of a forum with a session.
pub(crate) async fn listed(site: &Site, module: &str, session: &str) -> Value {
    site.get(session, &at(module, "/discussions")).await.ok().body
}

/// The titles of the discussions of a forum with a session.
pub(crate) async fn titles(site: &Site, module: &str, session: &str) -> Vec<String> {
    texts(&listed(site, module, session).await["items"], "title")
}

/// A field of each of some things.
pub(crate) fn texts(items: &Value, field: &str) -> Vec<String> {
    let items = items.as_array().unwrap();
    items
        .iter()
        .map(|item| item[field].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Tries to start a discussion.
pub(crate) async fn starts(site: &Site, module: &str, session: &str, title: &str) -> Answer {
    let first = json!({ "title": title, "body": format!("<p>About {title}</p>") });
    site.post(session, &at(module, "/discussions"), first).await
}

/// Starts a discussion; answers its id.
pub(crate) async fn start(site: &Site, module: &str, session: &str, title: &str) -> String {
    let made = starts(site, module, session, title).await.ok();
    made.body[0].as_str().unwrap().to_owned()
}

/// Tries to answer in a discussion.
pub(crate) async fn answers(site: &Site, discussion: &str, session: &str, answer: Value) -> Answer {
    site.post(session, &of(discussion, "/messages"), answer).await
}

/// Answers a discussion, or a message in it; answers the id of the message.
pub(crate) async fn say(
    site: &Site,
    discussion: &str,
    session: &str,
    (text, parent): (&str, Option<&str>),
) -> String {
    let answer = json!({ "body": format!("<p>{text}</p>"), "parent": parent });
    answers(site, discussion, session, answer).await.ok().id()
}

/// A page of the messages of a discussion, by its query.
pub(crate) async fn messages(site: &Site, discussion: &str, session: &str, query: &str) -> Value {
    site.get(session, &of(discussion, &format!("/messages?{query}")))
        .await
        .ok()
        .body
}

/// The texts of the answers of a discussion.
pub(crate) async fn said(site: &Site, discussion: &str, session: &str) -> Vec<String> {
    texts(&messages(site, discussion, session, "").await["items"], "body")
        .into_iter()
        .map(|body| body.replace("<p>", "").replace("</p>", ""))
        .collect()
}

/// Notes that all of a discussion was shown to somebody.
pub(crate) async fn reads(site: &Site, discussion: &str, session: &str) {
    site.post(session, &of(discussion, "/reading"), json!({}))
        .await
        .ok();
}

/// How many messages of the first discussion of a forum somebody has not read.
pub(crate) async fn unread(site: &Site, module: &str, session: &str) -> i64 {
    listed(site, module, session).await["items"][0]["unread"]
        .as_i64()
        .unwrap()
}

/// Changes a message from a version.
pub(crate) async fn edits(site: &Site, message: &str, session: &str, version: i64, change: Value) -> Answer {
    let path = format!("/activity_forum/messages/{message}");
    site.put_version(session, &path, &json!(version), change).await
}

/// Deletes a message.
pub(crate) async fn deletes(site: &Site, message: &str, session: &str) -> Answer {
    let path = format!("/activity_forum/messages/{message}");
    site.call(Method::DELETE, &path, Some(session), None).await
}

/// Leaves a discussion first or not, closed or not.
pub(crate) async fn arranges(site: &Site, discussion: &str, session: &str, how: Value) -> Answer {
    site.call(Method::PATCH, &of(discussion, ""), Some(session), Some(how))
        .await
}

/// The first message of a discussion.
pub(crate) async fn first(site: &Site, discussion: &str, session: &str) -> Value {
    messages(site, discussion, session, "").await["first"].clone()
}

/// Checks that something was refused with a code of the forum.
pub(crate) fn refused(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(
        (answer.status, answer.code()),
        (status, format!("activity_forum.{code}").as_str()),
        "{answer:?}"
    );
}

/// Runs a statement of a test on a table of the forum, whose name replaces `{}`.
pub(crate) async fn sql(site: &Site, table: &str, statement: &str) {
    let table = format!("{}.\"{table}\"", site.db.prefix().schema(TYPE));
    sqlx::raw_sql(sqlx::AssertSqlSafe(statement.replace("{}", &table)))
        .execute(site.db.pool())
        .await
        .unwrap();
}

/// The scope of a course module.
async fn scope(site: &Site, module: &str) -> String {
    let path = format!("/activities/course-modules/{module}");
    let read = site.get(&site.admin, &path).await.ok();
    read.body["scope"].as_str().unwrap().to_owned()
}

/// Sends a file for a message of a forum.
pub(crate) async fn send(site: &Site, module: &str, session: &str, name: &str) -> String {
    let scope = scope(site, module).await;
    site.upload(session, "activity_forum.files", &scope, name, name.as_bytes())
        .await
}

/// Whether somebody gets a file.
pub(crate) async fn gets(site: &Site, session: &str, file: &str) -> bool {
    let links = site
        .post(session, "/files/links", json!({ "files": [file] }))
        .await;
    links.status.is_success() && links.body.to_string().contains("http") || {
        let answer = site.raw(session, &format!("/files/files/{file}/content")).await;
        answer.status().is_success() || answer.status().is_redirection()
    }
}
