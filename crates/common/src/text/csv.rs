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
// @package   kampus-common
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Lists that are taken to a spreadsheet, as CSV.

/// Whether the whole of a text is a number with its sign, which starts as a formula does and is none: digits, with one
/// decimal separator at most, between digits.
fn signed_number(text: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let Some(number) = text.strip_prefix(['+', '-']) else {
        return false;
    };
    match number.split_once(['.', ',']) {
        Some((whole, decimals)) => digits(whole) && digits(decimals),
        None => digits(number),
    }
}

/// A field of a CSV line: quoted when it has to be, and never read as a formula by a spreadsheet.
#[must_use]
pub fn field(text: &str) -> String {
    let text = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) && !signed_number(text) {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    if text.contains([',', ';', '\t', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

/// A line of a CSV file, with its end.
#[must_use]
pub fn line<'f>(fields: impl IntoIterator<Item = &'f str>) -> String {
    line_with(',', fields)
}

/// A line of a CSV file with something else between its fields: `;` where the comma is that of the decimals.
#[must_use]
pub fn line_with<'f>(between: char, fields: impl IntoIterator<Item = &'f str>) -> String {
    let fields: Vec<String> = fields.into_iter().map(field).collect();
    format!("{}\n", fields.join(&between.to_string()))
}

/// What is between the fields of a file: whichever of a comma, a semicolon and a tab its first line has more of.
fn separator(text: &str) -> char {
    let mut found = [(',', 0), (';', 0), ('\t', 0)];
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' if !quoted => break,
            _ if !quoted => {
                for (separator, times) in &mut found {
                    *times += i32::from(*separator == c);
                }
            }
            _ => {}
        }
    }
    let most = found.iter().map(|(_, times)| *times).max();
    found
        .iter()
        .find(|(_, times)| Some(*times) == most)
        .map_or(',', |(separator, _)| *separator)
}

/// The lines of a CSV file as a spreadsheet writes it, with a comma, a semicolon or a tab between its fields; those with
/// nothing are left out. Each has the number of the line of the file it starts at, from 1.
#[must_use]
pub fn lines(text: &str) -> Vec<(usize, Vec<String>)> {
    let text = text.trim_start_matches('\u{feff}');
    let separator = separator(text);
    let mut lines = Vec::new();
    let (mut fields, mut field) = (Vec::new(), String::new());
    let (mut at, mut starts, mut quoted) = (1, 1, false);
    let mut chars = text.chars().chain(['\n']).peekable();
    while let Some(c) = chars.next() {
        at += usize::from(c == '\n');
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' if quoted || field.is_empty() => quoted = !quoted,
            _ if quoted => field.push(c),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                fields.push(std::mem::take(&mut field));
                let line = std::mem::take(&mut fields);
                if line.iter().any(|field: &String| !field.trim().is_empty()) {
                    lines.push((starts, line));
                }
                starts = at;
            }
            _ if c == separator => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    lines
}
