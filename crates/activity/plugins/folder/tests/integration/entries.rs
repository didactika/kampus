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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What is inside a folder: added, moved, deleted, and read by whoever may open it.

use axum::http::{Method, StatusCode};
use serde_json::json;

use super::support::site::site;
use super::world::{add, folder, paths, put_file};

#[tokio::test]
async fn files_and_folders_are_added_with_the_folders_they_are_in() {
    let site = site().await;
    let course = site.course("F1").await;
    let module = folder(&site, &course, "Readings").await;
    put_file(&site, &module, "Unit 1/Week 1", "Reading.txt", "one")
        .await
        .ok();
    let second = put_file(&site, &module, "Unit 1/Week 1", "Reading.txt", "two")
        .await
        .ok();
    assert_eq!(second.body["path"], "Unit 1/Week 1/Reading (2).txt");
    add(&site, &module, json!({ "name": "Unit 2" })).await.ok();
    assert_eq!(
        paths(&site, &module).await,
        [
            "Unit 1",
            "Unit 1/Week 1",
            "Unit 1/Week 1/Reading (2).txt",
            "Unit 1/Week 1/Reading.txt",
            "Unit 2"
        ]
    );

    let there = add(&site, &module, json!({ "name": "Unit 2" })).await;
    assert_eq!(
        (there.status, there.code()),
        (StatusCode::CONFLICT, "activity_folder.name_taken")
    );
    let inside_a_file = add(
        &site,
        &module,
        json!({ "folder": "Unit 1/Week 1/Reading.txt", "name": "x" }),
    )
    .await;
    assert_eq!(
        (inside_a_file.status, inside_a_file.code()),
        (StatusCode::CONFLICT, "activity_folder.not_a_folder")
    );
    for (added, rule) in [
        (json!({}), "required"),
        (json!({ "name": "a/b" }), "format"),
        (json!({ "name": ".." }), "format"),
        (json!({ "folder": "../..", "name": "a" }), "format"),
    ] {
        let refused = add(&site, &module, added).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY, "{refused:?}");
        assert_eq!(refused.body["fields"][0]["rule"], rule, "{refused:?}");
    }
    assert_eq!(
        paths(&site, &module).await.len(),
        5,
        "what is refused leaves nothing"
    );
    site.drop().await;
}

#[tokio::test]
async fn a_folder_is_moved_with_everything_inside_and_never_into_itself() {
    let site = site().await;
    let course = site.course("F2").await;
    let module = folder(&site, &course, "Readings").await;
    put_file(&site, &module, "Unit 1/Week 1", "Reading.txt", "one")
        .await
        .ok();
    put_file(&site, &module, "Unit 10", "Other.txt", "ten").await.ok();
    let read = site
        .get(&site.admin, &format!("/activity_folder/folders/{module}"))
        .await
        .ok();
    let id_of = |path: &str| {
        read.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["path"] == path)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let unit = format!("/activity_folder/folders/{module}/entries/{}", id_of("Unit 1"));
    let moved = async |entry: &str, path: &str| site.put(&site.admin, entry, json!({ "path": path })).await;

    let itself = moved(&unit, "Unit 1/Week 1/Unit 1").await;
    assert_eq!(
        (itself.status, itself.code()),
        (StatusCode::UNPROCESSABLE_ENTITY, "activity_folder.inside_itself")
    );
    let taken = moved(&unit, "Unit 10").await;
    assert_eq!(
        (taken.status, taken.code()),
        (StatusCode::CONFLICT, "activity_folder.name_taken")
    );
    assert_eq!(moved(&unit, "").await.status, StatusCode::UNPROCESSABLE_ENTITY);
    moved(&unit, "Unit 1").await.ok();
    moved(&unit, "Archive/2025").await.ok();
    assert_eq!(
        paths(&site, &module).await,
        [
            "Archive",
            "Archive/2025",
            "Archive/2025/Week 1",
            "Archive/2025/Week 1/Reading.txt",
            "Unit 10",
            "Unit 10/Other.txt"
        ]
    );

    let file = format!(
        "/activity_folder/folders/{module}/entries/{}",
        id_of("Unit 10/Other.txt")
    );
    moved(&file, "Ten.txt").await.ok();
    let read = site
        .get(&site.admin, &format!("/activity_folder/folders/{module}"))
        .await
        .ok();
    let ten = read.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["path"] == "Ten.txt")
        .unwrap();
    let kept = site
        .get(
            &site.admin,
            &format!("/files/files/{}", ten["file"].as_str().unwrap()),
        )
        .await
        .ok();
    assert_eq!(kept.body["name"], "Ten.txt", "it is saved with its new name");

    site.call(Method::DELETE, &unit, Some(&site.admin), None)
        .await
        .ok();
    assert_eq!(paths(&site, &module).await, ["Archive", "Ten.txt", "Unit 10"]);
    let gone = site.call(Method::DELETE, &unit, Some(&site.admin), None).await;
    assert_eq!(
        (gone.status, gone.code()),
        (StatusCode::NOT_FOUND, "activity_folder.entry_not_found")
    );
    site.drop().await;
}

#[tokio::test]
async fn whoever_opens_the_folder_reads_its_files_and_only_its_teachers_change_them() {
    let site = site().await;
    let course = site.course("F3").await;
    let module = folder(&site, &course, "Readings").await;
    let entry = put_file(&site, &module, "", "Reading.txt", "one").await.ok();
    let (learner, outsider) = (site.person("lea").await, site.person("otto").await);
    site.enrol(&course, "learner", &[&learner]).await;
    let path = format!("/activity_folder/folders/{module}");
    let file = format!("/files/files/{}", entry.body["file"].as_str().unwrap());

    let read = site.get(&learner.session, &path).await.ok();
    assert_eq!(
        (&read.body["manages"], &read.body["size"]),
        (&json!(false), &json!(3))
    );
    site.get(&learner.session, &file).await.ok();
    assert_eq!(
        site.get(&outsider.session, &file).await.status,
        StatusCode::NOT_FOUND
    );

    let one = format!("{path}/entries/{}", entry.id());
    for (method, at, body) in [
        (
            Method::POST,
            format!("{path}/entries"),
            Some(json!({ "name": "Mine" })),
        ),
        (Method::PUT, one.clone(), Some(json!({ "path": "Mine.txt" }))),
        (Method::DELETE, one, None),
    ] {
        let refused = site
            .call(method.clone(), &at, Some(&learner.session), body.clone())
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{method}: {refused:?}");
        assert_eq!(
            site.call(method, &at, None, body).await.status,
            StatusCode::NOT_FOUND
        );
    }

    site.change(&module, json!({ "visibility": { "mode": "hidden" } }))
        .await
        .ok();
    assert_eq!(
        site.get(&learner.session, &file).await.status,
        StatusCode::NOT_FOUND
    );
    site.drop().await;
}
