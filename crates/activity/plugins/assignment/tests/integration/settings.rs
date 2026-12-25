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

//! The settings of an assignment: those that do not go together, and what the campus writes for all.

use axum::http::StatusCode;
use serde_json::json;

use super::support::site::site;
use super::world::{TYPE, assignment, grade, hand_in, learners, read, refused};

#[tokio::test]
async fn settings_that_do_not_go_together_are_refused() {
    let site = site().await;
    let course = site.course("S1").await;
    for (settings, field) in [
        (
            json!({ "opens_at": "2027-02-01T00:00:00Z", "due_at": "2027-01-01T00:00:00Z" }),
            "settings.due_at",
        ),
        (
            json!({ "due_at": "2027-02-01T00:00:00Z", "cutoff_at": "2027-01-01T00:00:00Z" }),
            "settings.cutoff_at",
        ),
        (json!({ "file_kinds": "pdf, not/a kind" }), "settings.file_kinds"),
        (
            json!({ "max_grade": 10, "pass_grade": 11 }),
            "settings.pass_grade",
        ),
    ] {
        let answer = site.add(&course, TYPE, "My summer", settings).await;
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "settings_invalid");
        assert!(answer.body.to_string().contains(field), "{field}: {answer:?}");
    }
    let lea = learners(&site, &course, &["lea"]).await.remove(0);
    let module = assignment(&site, &course, json!({})).await;
    hand_in(&site, &module, &lea.session, "<p>One</p>").await.ok();
    grade(&site, &module, &site.admin, (&lea, 0), json!({ "value": "80" }))
        .await
        .ok();
    let lower = json!({ "settings": { "max_grade": 10 } });
    let answer = site.change(&module, lower).await;
    refused(&answer, StatusCode::CONFLICT, "grades_above");
    let enough = json!({ "settings": { "max_grade": 80 } });
    site.change(&module, enough).await.ok();
    site.drop().await;
}

#[tokio::test]
async fn what_people_accept_is_that_of_the_campus_unless_the_assignment_has_its_own() {
    let site = site().await;
    let course = site.course("S2").await;
    let module = assignment(&site, &course, json!({ "declaration": true })).await;
    let accepted = async || read(&site, &module, &site.admin).await["rules"]["declaration"].clone();
    assert_eq!(accepted().await, json!(null));
    site.setting(
        &site.admin,
        "activity_assignment.campus_declaration",
        json!("All mine"),
    )
    .await
    .ok();
    assert_eq!(accepted().await, "All mine");
    let own = json!({ "settings": { "declaration_text": "Only mine" } });
    site.change(&module, own).await.ok();
    assert_eq!(accepted().await, "Only mine");
    site.drop().await;
}
