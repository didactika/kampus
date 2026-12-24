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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The plugins of a folder, however deep they are.

use std::path::Path;

use crate::failure::{Failure, Result};

/// A plugin that was found.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// Its folder or its package inside the folder of the plugins, with forward slashes.
    pub path: String,
}

impl Found {
    /// The file of what is said of it.
    pub(super) fn file(&self) -> String {
        self.path.replace('/', ".") + ".json"
    }
}

/// The plugins of a folder: the packages, and each folder whose version file names a component. Those the tests of a
/// plugin invent are left out.
///
/// # Errors
///
/// When a folder cannot be read.
pub fn find(folder: &Path) -> Result<Vec<Found>> {
    let mut found = Vec::new();
    let mut folders = vec![(folder.to_owned(), String::new())];
    while let Some((folder, inside)) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| Failure::at(folder.display(), e))?;
        for entry in entries {
            let entry = entry.map_err(|e| Failure::at(folder.display(), e))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry
                .file_type()
                .map_err(|e| Failure::at(entry.path().display(), e))?;
            let path = if inside.is_empty() {
                name.clone()
            } else {
                format!("{inside}/{name}")
            };
            if kind.is_dir() {
                if !name.starts_with('.') && !matches!(name.as_str(), "tests" | "node_modules" | "vendor") {
                    folders.push((entry.path(), path));
                }
            } else if kind.is_file() && name == "version.php" && !inside.is_empty() {
                let text = std::fs::read(entry.path()).map_err(|e| Failure::at(entry.path().display(), e))?;
                if String::from_utf8_lossy(&text).contains("->component") {
                    found.push(Found { path: inside.clone() });
                }
            } else if kind.is_file() && entry.path().extension().is_some_and(|e| e == "zip") {
                found.push(Found { path });
            }
        }
    }
    found.sort();
    Ok(found)
}
