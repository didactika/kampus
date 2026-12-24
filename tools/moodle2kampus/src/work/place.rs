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

//! Where a function is in a file in Rust.

use std::ops::Range;

/// Where a function is, from its signature to its last brace; nothing when the file has none of that name.
pub(super) fn of(text: &str, name: &str) -> Option<Range<usize>> {
    let (mut at, mut start) = (0, None);
    for line in text.split_inclusive('\n') {
        if start.is_none() && !line.trim_start().starts_with("//") {
            start = line
                .match_indices("fn ")
                .find(|(i, _)| {
                    let named = line[i + 3..].strip_prefix(name);
                    named.is_some_and(|rest| rest.starts_with(['(', '<']))
                        && (*i == 0 || line[..*i].ends_with([' ', '\t']))
                })
                .map(|_| at + line.len() - line.trim_start().len());
        }
        at += line.len();
    }
    let start = start?;
    let (mut depth, mut opened) = (0_usize, false);
    for (offset, c) in Braces::new(&text[start..]) {
        if c == '{' {
            depth += 1;
            opened = true;
        } else {
            depth = depth.saturating_sub(1);
        }
        if opened && depth == 0 {
            return Some(start..start + offset + 1);
        }
    }
    None
}

/// The signature of a function, in one line.
pub(super) fn signature(function: &str) -> String {
    let end = Braces::new(function).next().map_or(function.len(), |(at, _)| at);
    let text = function[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    text.replace("( ", "(").replace(", )", ")").replace(",)", ")")
}

/// The braces of some code, without those of its texts, its characters and its comments.
struct Braces<'t> {
    /// The code.
    text: &'t str,
    /// Where it goes.
    at: usize,
}

impl<'t> Braces<'t> {
    /// Those of some code.
    const fn new(text: &'t str) -> Self {
        Self { text, at: 0 }
    }

    /// Goes past a text that starts here with its quote.
    fn past_text(&mut self) {
        let mut escaped = false;
        for (offset, c) in self.text[self.at + 1..].char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => {
                    self.at += offset + 2;
                    return;
                }
                _ => {}
            }
        }
        self.at = self.text.len();
    }

    /// Goes past what starts here and ends with something.
    fn past(&mut self, end: &str) {
        let rest = &self.text[self.at..];
        self.at += rest.find(end).map_or(rest.len(), |at| at + end.len());
    }
}

impl Iterator for Braces<'_> {
    type Item = (usize, char);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(c) = self.text[self.at..].chars().next() {
            let rest = &self.text[self.at..];
            if rest.starts_with("//") {
                self.past("\n");
            } else if rest.starts_with("/*") {
                self.past("*/");
            } else if rest.starts_with("r#\"") {
                self.at += 3;
                self.past("\"#");
            } else if c == '"' {
                self.past_text();
            } else if rest.starts_with("'{'") || rest.starts_with("'}'") || rest.starts_with("'\"'") {
                self.at += 3;
            } else {
                let found = self.at;
                self.at += c.len_utf8();
                if matches!(c, '{' | '}') {
                    return Some((found, c));
                }
            }
        }
        None
    }
}
