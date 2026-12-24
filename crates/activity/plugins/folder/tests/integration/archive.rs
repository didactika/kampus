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

//! A folder taken whole in one file.

use std::io::{Cursor, Read};

use axum::http::{StatusCode, header};
use http_body_util::BodyExt;
use serde_json::json;
use zip::ZipArchive;

use super::support::site::site;
use super::world::{add, folder, put_file};

#[tokio::test]
async fn a_folder_is_taken_whole_with_its_folders_by_whoever_opens_it() {
    let site = site().await;
    let course = site.course("A1").await;
    let learner = site.person("lea").await;
    site.enrol(&course, "learner", &[&learner]).await;
    let module = folder(&site, &course, "Lecturas: año 1").await;
    let path = format!("/activity_folder/folders/{module}/archive");
    let nothing = site.get(&learner.session, &path).await;
    assert_eq!(
        (nothing.status, nothing.code()),
        (StatusCode::CONFLICT, "activity_folder.archive_off")
    );

    let long = "All happy families are alike. ".repeat(150_000);
    put_file(&site, &module, "Unidad 1", "Novela.txt", &long)
        .await
        .ok();
    add(&site, &module, json!({ "name": "Vacía" })).await.ok();

    let answer = site.raw(&learner.session, &path).await;
    assert_eq!(answer.status(), StatusCode::OK);
    assert_eq!(answer.headers()[header::CONTENT_TYPE], "application/zip");
    let saved = answer.headers()[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(
        saved.starts_with("attachment;") && saved.contains("a%C3%B1o%201.zip"),
        "{saved}"
    );
    let data = answer.into_body().collect().await.unwrap().to_bytes();
    assert!(data.len() < long.len() / 10, "text is compressed: {}", data.len());
    let mut zip = ZipArchive::new(Cursor::new(data)).unwrap();
    let mut names: Vec<String> = zip.file_names().map(|name| name.unwrap().into_owned()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Lecturas_ año 1/Unidad 1/",
            "Lecturas_ año 1/Unidad 1/Novela.txt",
            "Lecturas_ año 1/Vacía/"
        ]
    );
    let mut content = String::new();
    zip.by_name("Lecturas_ año 1/Unidad 1/Novela.txt")
        .unwrap()
        .read_to_string(&mut content)
        .unwrap();
    assert!(content == long, "the content is the same");

    let outsider = site.person("otto").await;
    assert!(site.get(&outsider.session, &path).await.status.is_client_error());
    site.drop().await;
}

#[tokio::test]
async fn a_folder_is_not_offered_whole_when_its_teacher_or_the_campus_do_not() {
    let site = site().await;
    let course = site.course("A2").await;
    let module = folder(&site, &course, "Readings").await;
    put_file(&site, &module, "", "Reading.txt", &"a".repeat(1024 * 1024 + 1))
        .await
        .ok();
    let (path, archive) = (
        format!("/activity_folder/folders/{module}"),
        format!("/activity_folder/folders/{module}/archive"),
    );
    let offered = async || site.get(&site.admin, &path).await.ok().body["archive"].clone();
    assert_eq!(offered().await, "offered");
    site.setting(&site.admin, "activity_folder.archive_max_mb", json!(1))
        .await
        .ok();
    assert_eq!(offered().await, "too_large");
    assert_eq!(
        site.get(&site.admin, &archive).await.code(),
        "activity_folder.archive_too_large"
    );
    site.setting(&site.admin, "activity_folder.archive_max_mb", json!(2))
        .await
        .ok();
    site.change(&module, json!({ "settings": { "archive": false } }))
        .await
        .ok();
    assert_eq!(offered().await, "off");
    assert_eq!(
        site.get(&site.admin, &archive).await.code(),
        "activity_folder.archive_off"
    );
    site.drop().await;
}
