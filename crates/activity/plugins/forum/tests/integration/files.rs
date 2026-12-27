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

//! The files of a message: read by whoever reads it, within what the forum takes, and copied to each group.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::site::site;
use super::world::{at, edits, first, forum, gets, learners, refused, send};

#[tokio::test]
async fn a_message_has_files_whoever_reads_it_reads() {
    let site = site().await;
    let course = site.course("X1").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    let otto = site.person("otto").await;
    let module = forum(&site, &course, json!({ "max_files": 1 })).await;
    let (one, two) = (
        send(&site, &module, &lea.session, "one.txt").await,
        send(&site, &module, &lea.session, "two.txt").await,
    );
    let path = at(&module, "/discussions");
    let many = json!({ "title": "Notes", "body": "", "files": [one, two] });
    let many = site.post(&lea.session, &path, many).await;
    refused(&many, StatusCode::UNPROCESSABLE_ENTITY, "message_invalid");
    let made = json!({ "title": "Notes", "body": "", "files": [one] });
    let made = site.post(&lea.session, &path, made).await.ok().body;
    let discussion = made[0].as_str().unwrap();
    let message = first(&site, discussion, &tom.session).await;
    assert_eq!(message["files"][0]["name"], "one.txt");
    assert!(gets(&site, &tom.session, &one).await);
    assert!(!gets(&site, &otto.session, &one).await);
    let id = message["id"].as_str().unwrap();
    let change = json!({ "title": "Notes", "body": "", "files": [two] });
    let changed = edits(&site, id, &lea.session, 1, change).await.ok().body;
    assert_eq!(changed["files"][0]["name"], "two.txt");
    assert!(
        !gets(&site, &lea.session, &one).await,
        "the one left out is deleted"
    );
    site.drop().await;
}

#[tokio::test]
async fn each_group_has_its_own_copy_of_the_files() {
    let site = site().await;
    let course = site.course("X2").await;
    let [lea, tom] = learners(&site, &course, ["lea", "tom"]).await;
    site.work_apart(&course).await;
    let red = site.group(&course, "Red", &[&lea]).await;
    let blue = site.group(&course, "Blue", &[&tom]).await;
    let module = forum(&site, &course, json!({})).await;
    let file = send(&site, &module, &site.admin, "plan.txt").await;
    let both = json!({ "title": "Plan", "body": "<p>Look</p>", "files": [file], "groups": [red, blue] });
    let made = site
        .post(&site.admin, &at(&module, "/discussions"), both)
        .await
        .ok()
        .body;
    let file_of = |message: Value| message["files"][0]["id"].as_str().unwrap().to_owned();
    let of_lea = file_of(first(&site, made[0].as_str().unwrap(), &lea.session).await);
    let of_tom = file_of(first(&site, made[1].as_str().unwrap(), &tom.session).await);
    assert_ne!(of_lea, of_tom);
    assert!(gets(&site, &tom.session, &of_tom).await);
    assert!(!gets(&site, &tom.session, &of_lea).await);
    site.drop().await;
}
