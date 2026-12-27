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

//! The small pieces of what is written in Rust: texts between quotes, documentation and names.

/// A text between quotes.
pub(super) fn quoted(text: &str) -> String {
    format!("{text:?}")
}

/// A list of texts between quotes, separated by commas.
pub(super) fn list<T: AsRef<str>>(texts: impl IntoIterator<Item = T>) -> String {
    texts
        .into_iter()
        .map(|t| quoted(t.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A sentence of documentation: on one line, with its names between backticks and its full stop.
pub(super) fn sentence(text: &str) -> String {
    let text = if text.matches('`').count().is_multiple_of(2) {
        text.to_owned()
    } else {
        text.replace('`', "")
    };
    let mut words: Vec<String> = Vec::new();
    let mut quoted = false;
    for part in text.split_whitespace() {
        let marks = part.matches('`').count();
        words.push(if quoted || marks > 0 {
            part.to_owned()
        } else {
            word(part)
        });
        quoted ^= !marks.is_multiple_of(2);
    }
    let text = words.join(" ");
    if text.is_empty() || text.ends_with(['.', ':', '?', '!']) {
        text
    } else {
        text + "."
    }
}

/// A comment of documentation, wrapped, with an indentation.
pub(super) fn doc(text: &str, indentation: usize) -> String {
    comment(text, indentation, "///")
}

/// A comment, wrapped, with an indentation and a mark before each line.
pub(super) fn comment(text: &str, indentation: usize, mark: &str) -> String {
    let space = " ".repeat(indentation);
    let mut written = String::new();
    let mut line = String::new();
    for word in sentence(text).split(' ') {
        if !line.is_empty()
            && line.chars().count() + word.chars().count() + indentation + mark.len() + 2 > 118
        {
            written.push_str(&format!("{space}{mark} {line}\n"));
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    written.push_str(&format!("{space}{mark} {line}\n"));
    written
}

/// A word of documentation: between backticks when it is a name of the code.
fn word(word: &str) -> String {
    let start = word.find(|c: char| c.is_alphanumeric() || c == '$').unwrap_or(0);
    let end = word
        .rfind(|c: char| c.is_alphanumeric() || c == ')' && word[start..].contains('('))
        .map_or(word.len(), |at| {
            at + word[at..].chars().next().map_or(1, char::len_utf8)
        });
    if let Some(at) = word.find("http://").or_else(|| word.find("https://")) {
        let address = word[at..].trim_end_matches(['>', ')', '.', ',', ']', ';']);
        let before = word[..at].replace(['<', '>', '[', ']'], "");
        let after = word[at + address.len()..].replace(['<', '>', '[', ']'], "");
        return format!("{before}<{address}>{after}");
    }
    if start >= end {
        return word.replace(['<', '>', '[', ']'], "");
    }
    let middle = &word[start..end];
    let inside_capital = middle
        .char_indices()
        .skip(1)
        .any(|(at, c)| c.is_uppercase() && middle[..at].ends_with(char::is_lowercase));
    let bare = middle.strip_suffix('s').unwrap_or(middle);
    let is_type = bare.starts_with(char::is_uppercase)
        && bare.chars().all(char::is_alphanumeric)
        && bare.chars().filter(|c| c.is_uppercase()).count() > 1
        && bare.contains(char::is_lowercase);
    let is_type = is_type || inside_capital;
    if middle.contains(['_', '\\', '$', '<', '>', '[', ']', '*'])
        || middle.contains("::")
        || middle.ends_with("()")
        || is_type
    {
        let before = word[..start].trim_end_matches('\\');
        format!("{before}`{middle}`{}", &word[end..])
    } else {
        word.replace(['<', '>', '[', ']'], "")
    }
}

/// A whole number with `_` between its thousands.
pub(crate) fn whole(number: &impl ToString) -> String {
    let number = number.to_string();
    let digits = number.trim_start_matches('-');
    let mut text = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && digits.len() > 4 && (digits.len() - position).is_multiple_of(3) {
            text.push('_');
        }
        text.push(digit);
    }
    if number.starts_with('-') {
        format!("-{text}")
    } else {
        text
    }
}

/// The constants of the files a plugin declares things in, whose names nothing it declares may take.
const TAKEN: &[&str] = &[
    "EVENTS",
    "PERMISSIONS",
    "SETTINGS",
    "STEPS",
    "TEMPLATES",
    "TYPES",
    "HANDLERS",
];

/// The name of the constant of something a plugin declares.
pub(crate) fn constant(name: &str) -> String {
    let constant = crate::model::name::constant(name);
    if TAKEN.contains(&constant.as_str()) {
        constant + "_OWN"
    } else {
        constant
    }
}
