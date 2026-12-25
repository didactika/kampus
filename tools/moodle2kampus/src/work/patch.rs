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

//! The answers of an assistant: a unified diff, put on the files of a plugin by what each change has around it and not by
//! its line numbers, which are often wrong.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use super::Line;
use crate::failure::{Failure, Result};

/// The folders an answer may change.
const FOLDERS: [&str; 3] = ["src", "tests", "web"];

/// The files an answer may add some lines to.
pub(super) const DECLARED: [&str; 2] = ["Cargo.toml", "version.toml"];

/// What the lines of an answer may not add: they leave the work undone or silence what checks it.
const REFUSED: [&str; 8] = [
    "todo!(",
    "unimplemented!(",
    "#[ignore",
    "#[allow(",
    "#[expect(",
    "#![allow(",
    "unsafe ",
    "include_str!(",
];

/// The changes of a file.
#[derive(Debug, Default)]
struct Change {
    /// Its path.
    path: String,
    /// Whether the file is new.
    new: bool,
    /// Its hunks.
    hunks: Vec<Hunk>,
}

/// A change with what is around it.
#[derive(Debug, Default)]
struct Hunk {
    /// The line it says it starts at.
    line: usize,
    /// The lines that were there.
    before: Vec<String>,
    /// The lines that are now.
    after: Vec<String>,
    /// The lines it adds.
    added: Vec<String>,
}

/// Why the changes of a file may not be made; nothing when they may.
fn refusal(change: &Change, may_need: &[Line]) -> Option<String> {
    let path = &change.path;
    if DECLARED.contains(&path.as_str()) {
        let takes = change
            .hunks
            .iter()
            .any(|h| h.before.len() + h.added.len() != h.after.len());
        let wrong = change.hunks.iter().flat_map(|h| &h.added).find(|added| {
            let line = added.trim();
            !line.is_empty()
                && line != "[requires]"
                && !may_need.iter().any(|l| l.file == *path && l.line == line)
        });
        return match wrong {
            _ if takes || change.new => Some("an answer only adds lines to it".to_owned()),
            Some(line) => Some(format!("`{}` is not one of the lines it may add", line.trim())),
            None => None,
        };
    }
    let inside = Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    if !inside || !FOLDERS.iter().any(|f| path.starts_with(&format!("{f}/"))) {
        return Some("an answer only changes the files under src, tests and web".to_owned());
    }
    let mut added = change.hunks.iter().flat_map(|h| &h.added);
    let found = added.find_map(|line| REFUSED.iter().find(|refused| line.contains(**refused)))?;
    Some(format!("an answer may not add `{}`", found.trim()))
}

/// The files that are left after an answer, from those there are; the text around the diff is left out. To the packages
/// and the version of the plugin it adds only lines of those it may need.
///
/// # Errors
///
/// When there is no diff, it leaves the folders of the code, takes a file away, or a change is not where it says.
pub fn apply(
    files: &BTreeMap<String, String>,
    answer: &str,
    may_need: &[Line],
) -> Result<BTreeMap<String, String>> {
    let changes = read(answer)?;
    if changes.is_empty() {
        return Err(Failure::new("the answer has no unified diff"));
    }
    let mut now = files.clone();
    for change in changes {
        let path = &change.path;
        if let Some(why) = refusal(&change, may_need) {
            return Err(Failure::at(path, why));
        }
        let mut text = match (now.get(path), change.new) {
            (Some(_), true) => return Err(Failure::at(path, "the file is there already")),
            (None, false) => return Err(Failure::at(path, "there is no such file")),
            (Some(text), false) => text.clone(),
            (None, true) => String::new(),
        };
        for hunk in &change.hunks {
            text = put(&text, hunk).map_err(|why| Failure::at(path, why))?;
        }
        now.insert(path.clone(), text);
    }
    Ok(now)
}

/// Reads the changes of a diff.
fn read(answer: &str) -> Result<Vec<Change>> {
    let lines: Vec<&str> = answer.lines().collect();
    let mut changes: Vec<Change> = Vec::new();
    let mut inside = false;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        let next = lines.get(at + 1).copied().unwrap_or_default();
        if line.starts_with("--- ") && next.starts_with("+++ ") {
            let (old, new) = (path(&line[4..], "a/"), path(&next[4..], "b/"));
            if new == "/dev/null" {
                return Err(Failure::at(old, "an answer may not take a file away"));
            }
            changes.push(Change {
                new: old == "/dev/null",
                path: new,
                hunks: Vec::new(),
            });
            inside = false;
            at += 2;
            continue;
        }
        if let (true, Some(change)) = (line.starts_with("@@"), changes.last_mut()) {
            change.new |= line.starts_with("@@ -0,0 ");
            change.hunks.push(Hunk {
                line: starts(line),
                ..Hunk::default()
            });
            inside = true;
        } else if let (true, Some(hunk)) = (inside, changes.last_mut().and_then(|c| c.hunks.last_mut())) {
            inside = hunk.take(line);
        }
        at += 1;
    }
    for hunk in changes.iter_mut().flat_map(|c| &mut c.hunks) {
        hunk.trim();
    }
    Ok(changes)
}

/// The path of a file in a diff.
fn path(text: &str, prefix: &str) -> String {
    let text = text.split('\t').next().unwrap_or_default().trim();
    text.strip_prefix(prefix).unwrap_or(text).to_owned()
}

/// The line a hunk says it starts at.
fn starts(header: &str) -> usize {
    let digits = header.split('-').nth(1).unwrap_or_default();
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    digits[..end].parse().unwrap_or(1)
}

impl Hunk {
    /// Takes a line; answers whether it was one of the hunk.
    fn take(&mut self, line: &str) -> bool {
        let mut letters = line.chars();
        let sign = letters.next();
        let rest = letters.as_str().to_owned();
        match sign {
            None | Some(' ') => {
                self.before.push(rest.clone());
                self.after.push(rest);
            }
            Some('-') => self.before.push(rest),
            Some('+') => {
                self.after.push(rest.clone());
                self.added.push(rest);
            }
            Some('\\') => {}
            Some(_) => return false,
        }
        true
    }

    /// Takes away the empty lines after it, which are of the text around the diff.
    fn trim(&mut self) {
        while self.before.last().is_some_and(String::is_empty)
            && self.after.last().is_some_and(String::is_empty)
        {
            self.before.pop();
            self.after.pop();
        }
    }
}

/// Puts a hunk where the lines it had are: nearest to the line it says.
fn put(text: &str, hunk: &Hunk) -> std::result::Result<String, String> {
    let mut lines: Vec<&str> = text.lines().collect();
    let count = hunk.before.len();
    let wanted = hunk.line.saturating_sub(1);
    let found = if count == 0 {
        if lines.is_empty() {
            Some(0)
        } else {
            return Err("a change that takes nothing away has to show the lines around it".to_owned());
        }
    } else {
        (0..(lines.len() + 1).saturating_sub(count))
            .filter(|at| {
                lines[*at..at + count]
                    .iter()
                    .zip(&hunk.before)
                    .all(|(a, b)| a.trim_end() == b.trim_end())
            })
            .min_by_key(|at| at.abs_diff(wanted))
    };
    let Some(at) = found else {
        let first = hunk.before.iter().find(|l| !l.trim().is_empty());
        return Err(format!(
            "the lines of the change that starts with `{}` are not in the file",
            first.map_or("", |l| l.trim())
        ));
    };
    lines.splice(at..at + count, hunk.after.iter().map(String::as_str));
    Ok(lines.join("\n") + "\n")
}
