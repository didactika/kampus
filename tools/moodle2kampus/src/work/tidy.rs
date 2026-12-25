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
//! What nothing needs any more once a function is finished: the helper of the functions that wait, and the files of the
//! service whose functions all went.

use std::collections::BTreeMap;

use super::place;

/// The file of what the functions ask Kampus for.
const SUPPORT: &str = "src/support/mod.rs";

/// The helper, as a name.
const WAITING: &str = "waiting";

/// The folder of the functions.
const SERVICE: &str = "src/service/";

/// Takes the import of the helper out of the files that call it no more, and the helper itself after the last one; the
/// files of the service that say nothing go too.
pub(super) fn tidy(files: &mut BTreeMap<String, String>) {
    let empty: Vec<String> = files
        .iter()
        .filter(|(path, text)| path.starts_with(SERVICE) && !path.ends_with("/mod.rs") && says_nothing(text))
        .map(|(path, _)| path.clone())
        .collect();
    for path in empty {
        files.remove(&path);
        let name = path.trim_start_matches(SERVICE).trim_end_matches(".rs");
        if let Some(parts) = files.get_mut(&format!("{SERVICE}mod.rs")) {
            *parts = parts.replacen(&format!("\nmod {name};\n"), "\n", 1);
        }
    }
    let mut calls = false;
    for (path, text) in files.iter_mut().filter(|(path, _)| path.starts_with("src/")) {
        if path == SUPPORT {
            continue;
        }
        if text.contains("waiting(") {
            calls = true;
        } else if let Some(now) = without_import(text) {
            *text = now;
        }
    }
    if let (false, Some(support)) = (calls, files.get_mut(SUPPORT))
        && let Some(now) = without_helper(support)
    {
        *support = now;
    }
}

/// Whether a file has only its notice, its imports and an empty block of its service.
fn says_nothing(text: &str) -> bool {
    let code: String = text
        .lines()
        .map(str::trim)
        .filter(|line| {
            let imports = line.starts_with("use ") && line.ends_with(';');
            !imports && !line.starts_with("//")
        })
        .collect();
    code.is_empty()
        || code
            .strip_prefix("impl ")
            .and_then(|rest| rest.split_once('{'))
            .is_some_and(|(_, inside)| inside == "}")
}

/// A file without the import of the helper; nothing when it has none.
fn without_import(text: &str) -> Option<String> {
    let line = text.split_inclusive('\n').find(|line| {
        let names = line.strip_prefix("use crate::support::");
        names.is_some_and(|names| {
            names
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|name| name == WAITING)
        })
    })?;
    let names: Vec<&str> = line
        .trim_end()
        .trim_start_matches("use crate::support::")
        .trim_matches(['{', '}', ';'])
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != WAITING)
        .collect();
    let now = match names.as_slice() {
        [] => String::new(),
        [only] => format!("use crate::support::{only};\n"),
        several => format!("use crate::support::{{{}}};\n", several.join(", ")),
    };
    Some(text.replacen(line, &now, 1))
}

/// The support without the helper and its documentation; nothing when it has none.
fn without_helper(text: &str) -> Option<String> {
    let found = place::of(text, WAITING)?;
    let mut start = found.start;
    while let Some(line) = text[..start].split_inclusive('\n').next_back() {
        if !line.starts_with("///") {
            break;
        }
        start -= line.len();
    }
    let rest = text[found.end..].trim_start_matches(['\r', '\n']);
    Some(format!("{}{rest}", &text[..start]))
}
