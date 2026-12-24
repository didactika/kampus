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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The icons of a plugin. An SVG document may carry scripts, styles and addresses, so none is kept: only the shape is
//! read, the box it is drawn in and its paths, and the campus writes the document around them.

use serde::{Deserialize, Serialize};

/// The longest shape, in bytes.
const MAX_SHAPE: usize = 12 * 1024;

/// The shape of an icon, drawn in one colour that the campus chooses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Icon {
    /// The box it is drawn in: four numbers.
    pub view_box: String,
    /// Its paths, one after another.
    pub path: String,
}

/// The attributes of a tag; none when it is not well written.
fn attributes(mut text: &str) -> Option<Vec<(&str, &str)>> {
    let mut found = Vec::new();
    loop {
        text = text.trim_start();
        if text.is_empty() {
            return Some(found);
        }
        let (name, rest) = text.split_once('=')?;
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, rest) = rest.get(1..)?.split_once(quote)?;
        found.push((name.trim(), value));
        text = rest;
    }
}

/// The value of an attribute.
fn attribute<'t>(attributes: &[(&str, &'t str)], name: &str) -> Option<&'t str> {
    attributes
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, value)| *value)
}

/// Whether a text is four finite numbers, the last two above zero.
fn is_box(text: &str) -> bool {
    let numbers: Vec<f64> = text.split_whitespace().filter_map(|n| n.parse().ok()).collect();
    text.len() <= 64
        && text.split_whitespace().count() == 4
        && numbers.len() == 4
        && numbers.iter().all(|n| n.is_finite() && n.abs() <= 10_000.0)
        && numbers[2] > 0.0
        && numbers[3] > 0.0
}

/// Whether a text is the data of a path: the letters of its commands and numbers.
fn is_path_data(text: &str) -> bool {
    text.trim_start().starts_with(['M', 'm'])
        && text.bytes().all(|b| {
            b.is_ascii_digit()
                || b.is_ascii_whitespace()
                || matches!(b, b'.' | b',' | b'-' | b'+' | b'e' | b'E')
                || b"MmLlHhVvCcSsQqTtAaZz".contains(&b)
        })
}

impl Icon {
    /// Reads the shape of a document made of one `svg` with `path` and nothing else that draws; none for any other.
    #[must_use]
    pub fn parse(document: &str) -> Option<Self> {
        let mut view_box = None;
        let mut path = String::new();
        let mut rest = document.trim();
        while !rest.is_empty() {
            let (text, tagged) = rest.split_once('<')?;
            if !text.trim().is_empty() {
                return None;
            }
            let (tag, after) = tagged.split_once('>')?;
            rest = after.trim_start();
            if matches!(tag, "/svg" | "/path") {
                continue;
            }
            let tag = tag.trim_end_matches('/').trim();
            let (name, written) = tag.split_once(char::is_whitespace)?;
            let written = attributes(written)?;
            match name {
                "svg" if view_box.is_none() => {
                    view_box = Some(attribute(&written, "viewBox").filter(|b| is_box(b))?.to_owned());
                }
                "path" if view_box.is_some() => {
                    if attribute(&written, "fill") == Some("none") {
                        continue;
                    }
                    let data = attribute(&written, "d").filter(|d| is_path_data(d))?;
                    path.push_str(data.trim());
                }
                _ => return None,
            }
        }
        (!path.is_empty() && path.len() <= MAX_SHAPE).then_some(Self {
            view_box: view_box?,
            path,
        })
    }
}
