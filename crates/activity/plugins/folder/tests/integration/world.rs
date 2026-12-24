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

//! What the tests of a folder do again and again.

use serde_json::{Value, json};

use super::support::site::{Answer, Course, Site};

/// The type.
pub(crate) const TYPE: &str = "activity_folder";

/// Adds an empty folder to a course.
pub(crate) async fn folder(site: &Site, course: &Course, title: &str) -> String {
    site.add(course, TYPE, title, json!({})).await.ok().id()
}

/// Adds a file with some content at a place of a folder.
pub(crate) async fn put_file(site: &Site, module: &str, folder: &str, name: &str, content: &str) -> Answer {
    let scope = site
        .get(&site.admin, &format!("/activities/course-modules/{module}"))
        .await
        .ok()
        .body["scope"]
        .as_str()
        .unwrap()
        .to_owned();
    let file = site
        .upload(
            &site.admin,
            "activity_folder.files",
            &scope,
            name,
            content.as_bytes(),
        )
        .await;
    add(site, module, json!({ "folder": folder, "file": file })).await
}

/// Adds something to a folder.
pub(crate) async fn add(site: &Site, module: &str, added: Value) -> Answer {
    site.post(
        &site.admin,
        &format!("/activity_folder/folders/{module}/entries"),
        added,
    )
    .await
}

/// The paths inside a folder.
pub(crate) async fn paths(site: &Site, module: &str) -> Vec<String> {
    let read = site
        .get(&site.admin, &format!("/activity_folder/folders/{module}"))
        .await
        .ok();
    read.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["path"].as_str().unwrap().to_owned())
        .collect()
}
