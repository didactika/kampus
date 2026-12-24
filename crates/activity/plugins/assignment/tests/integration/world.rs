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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the tests of an assignment do again and again.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::{Answer, Course, Person, Site};

/// The type.
pub(crate) const TYPE: &str = "activity_assignment";

/// The area of the files people hand in.
pub(crate) const WORK: &str = "activity_assignment.work";

/// The area of the files given back with a grade.
pub(crate) const FEEDBACK: &str = "activity_assignment.feedback";

/// Adds an assignment that takes a text and files to a course, with some settings of its own.
pub(crate) async fn assignment(site: &Site, course: &Course, more: Value) -> String {
    let mut settings = json!({ "about": "<p>Tell your summer.</p>", "hand_in": "both" });
    for (key, value) in more.as_object().unwrap() {
        settings[key] = value.clone();
    }
    site.add(course, TYPE, "My summer", settings).await.ok().id()
}

/// People of a course who learn in it.
pub(crate) async fn learners(site: &Site, course: &Course, names: &[&str]) -> Vec<Person> {
    let mut people = Vec::new();
    for name in names {
        people.push(site.person(name).await);
    }
    site.enrol(course, "learner", &people.iter().collect::<Vec<_>>())
        .await;
    people
}

/// The path of an assignment, with something after it.
pub(crate) fn at(module: &str, rest: &str) -> String {
    format!("/activity_assignment/assignments/{module}{rest}")
}

/// Reads an assignment with a session.
pub(crate) async fn read(site: &Site, module: &str, session: &str) -> Value {
    site.get(session, &at(module, "")).await.ok().body
}

/// Saves work changed from a version.
pub(crate) async fn save(site: &Site, module: &str, session: &str, version: i64, work: Value) -> Answer {
    site.put_version(session, &at(module, "/work"), &json!(version), work)
        .await
}

/// Hands a text in, from the version there is.
pub(crate) async fn hand_in(site: &Site, module: &str, session: &str, text: &str) -> Answer {
    let version = read(site, module, session).await["mine"]["version"]
        .as_i64()
        .unwrap();
    save(
        site,
        module,
        session,
        version,
        json!({ "text": text, "hand_in": true }),
    )
    .await
}

/// Reads the work of somebody with a session.
pub(crate) async fn work_of(site: &Site, module: &str, session: &str, person: &Person) -> Answer {
    site.get(session, &at(module, &format!("/submissions/{}", person.id)))
        .await
}

/// The version of the work of somebody that whoever grades reads now.
pub(crate) async fn version_of(site: &Site, module: &str, person: &Person) -> i64 {
    let read = work_of(site, module, &site.admin, person).await;
    read.body["version"].as_i64().unwrap_or_default()
}

/// Grades the work of somebody, from a version of their grade, having read the work there is unless it says another.
pub(crate) async fn grade(
    site: &Site,
    module: &str,
    session: &str,
    (person, version): (&Person, i64),
    mut grading: Value,
) -> Answer {
    if grading.get("work_version").is_none() {
        grading["work_version"] = json!(version_of(site, module, person).await);
    }
    let path = at(module, &format!("/submissions/{}/grade", person.id));
    site.put_version(session, &path, &json!(version), grading).await
}

/// Gives the work of somebody back as it is now, with a note.
pub(crate) async fn give_back(
    site: &Site,
    module: &str,
    session: &str,
    person: &Person,
    note: &str,
) -> Answer {
    let path = at(module, &format!("/submissions/{}/return", person.id));
    let looked_at = version_of(site, module, person).await;
    site.post(session, &path, json!({ "note": note, "work_version": looked_at }))
        .await
}

/// Sends a file for the work or the grade of an assignment; answers its id.
pub(crate) async fn send(site: &Site, module: &str, session: &str, area: &str, name: &str) -> String {
    let scope = scope(site, module).await;
    site.upload(session, area, &scope, name, name.as_bytes()).await
}

/// The scope of a course module.
pub(crate) async fn scope(site: &Site, module: &str) -> String {
    let path = format!("/activities/course-modules/{module}");
    let read = site.get(&site.admin, &path).await.ok();
    read.body["scope"].as_str().unwrap().to_owned()
}

/// Checks that something was refused with a code.
pub(crate) fn refused(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(
        (answer.status, answer.code()),
        (status, format!("activity_assignment.{code}").as_str()),
        "{answer:?}"
    );
}

/// What happened to some work, the last first.
pub(crate) fn happened(reviewing: &Value) -> Vec<&str> {
    let history = reviewing["history"].as_array().unwrap();
    history.iter().map(|h| h["what"].as_str().unwrap()).collect()
}
