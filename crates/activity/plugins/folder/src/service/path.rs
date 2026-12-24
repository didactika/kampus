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

//! The paths of what is inside a folder: names separated by `/`, each one a file or a folder may have in any system a
//! person takes them to.

use kampus_common::{Error, FieldError, Result};

/// The longest path, in characters.
pub const MAX_PATH: usize = 1_000;

/// The longest name, in bytes: the most any system takes.
const MAX_NAME: usize = 255;

/// Whether a file or a folder may have a name.
#[must_use]
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name != "."
        && name != ".."
        && name.trim() == name
        && !name.ends_with('.')
        && !name.contains(|c: char| c.is_control() || "/\\:*?\"<>|".contains(c))
}

/// A name as a file is kept with, out of one that some system lets it have.
#[must_use]
pub fn name_of(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let safe = safe.trim();
    let cut = &safe[..safe.floor_char_boundary(MAX_NAME)];
    let name = cut.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    if is_name(name) { name } else { "_" }.to_owned()
}

/// A path written by a person, checked name by name.
///
/// # Errors
///
/// `validation` (`activity_folder.path_invalid`) in the field `path`.
pub fn checked(path: &str) -> Result<&str> {
    let rule = if path.chars().count() > MAX_PATH {
        "max_length"
    } else if path.is_empty() {
        "required"
    } else if path.split('/').all(is_name) {
        return Ok(path);
    } else {
        "format"
    };
    Err(Error::validation(
        "activity_folder.path_invalid",
        vec![FieldError::new("path", rule)],
    ))
}

/// The path of a name inside a folder; the root is empty.
#[must_use]
pub fn within(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The folders a path is in, from the root.
pub fn parents(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at])
}

/// The nth name for a file whose own is taken: `Reading.pdf` is `Reading (2).pdf`.
#[must_use]
pub fn numbered(path: &str, n: usize) -> String {
    let name = path.rfind('/').map_or(0, |at| at + 1);
    match path[name..].rfind('.').filter(|at| *at > 0) {
        Some(dot) => format!("{} ({n}){}", &path[..name + dot], &path[name + dot..]),
        None => format!("{path} ({n})"),
    }
}
