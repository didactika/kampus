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

//! The modules a script of the browser asks for, read from its imports.

/// The modules a script imports, each with its line.
pub(super) fn imports(text: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let mut list: Option<String> = None;
    for (position, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with("//") || line.starts_with('*') {
            continue;
        }
        if line.contains("define(") || line.contains("require(") || line.contains("import(") || list.is_some()
        {
            let mut pending = list.take().unwrap_or_default();
            let start = if pending.is_empty() {
                line.find(['[', '(']).unwrap_or(0)
            } else {
                0
            };
            pending.push_str(line.get(start..).unwrap_or(""));
            let complete = pending.contains(']') || pending.contains(')') || pending.len() > 4000;
            if complete {
                let end = pending.find([']', ')']).unwrap_or(pending.len());
                let inside = pending.get(..end).unwrap_or("");
                found.extend(quoted(inside).into_iter().map(|m| (m, position + 1)));
            } else {
                list = Some(pending);
            }
            continue;
        }
        let import =
            line.starts_with("import ") || line.starts_with("} from ") || line.starts_with("export ");
        if import && let Some(module) = quoted(line).pop() {
            found.push((module, position + 1));
        }
    }
    found.retain(|(module, _)| {
        !module.is_empty()
            && !module.starts_with('.')
            && module
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-/@.".contains(c))
    });
    found
}

/// The texts between quotes of a line.
fn quoted(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<(char, String)> = None;
    for c in line.chars() {
        match &mut open {
            Some((quote, text)) => {
                if c == *quote {
                    found.push(std::mem::take(text));
                    open = None;
                } else {
                    text.push(c);
                }
            }
            None if c == '\'' || c == '"' => open = Some((c, String::new())),
            None => {}
        }
    }
    found
}
