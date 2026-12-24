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

//! The documentation comments of PHP.

/// A documentation comment, by its parts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocBlock {
    /// Its text before the tags, one line per paragraph.
    pub summary: String,
    /// The type and the text of each parameter, by its name.
    pub parameters: Vec<(String, String, String)>,
    /// The type and the text of the answer.
    pub returns: Option<(String, String)>,
    /// The type of a property.
    pub ty: Option<String>,
    /// The rest of its tags, by name.
    pub tags: Vec<(String, String)>,
}

impl DocBlock {
    /// Reads a comment; none when it is not a documentation comment.
    #[must_use]
    pub fn parse(comment: &str) -> Option<Self> {
        let inside = comment.trim().strip_prefix("/**")?.strip_suffix("*/")?;
        let mut doc = Self::default();
        let mut entries: Vec<String> = Vec::new();
        let mut summary: Vec<String> = vec![String::new()];
        for line in inside.lines() {
            let line = line.trim().trim_start_matches('*').trim();
            if line.starts_with('@') {
                entries.push(line.to_owned());
            } else if let Some(last) = entries.last_mut() {
                if !line.is_empty() {
                    last.push(' ');
                    last.push_str(line);
                }
            } else if line.is_empty() {
                summary.push(String::new());
            } else if let Some(paragraph) = summary.last_mut() {
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(line);
            }
        }
        summary.retain(|p| !p.is_empty());
        doc.summary = summary.join("\n");
        for entry in entries {
            doc.tag(&entry);
        }
        Some(doc)
    }

    /// Adds a tag.
    fn tag(&mut self, entry: &str) {
        let (name, rest) = entry.split_once(char::is_whitespace).unwrap_or((entry, ""));
        let rest = rest.trim();
        let (ty, text) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        match name {
            "@param" => {
                let (ty, text) = if ty.starts_with('$') {
                    ("", rest)
                } else {
                    (ty, text)
                };
                let (variable, text) = text
                    .trim()
                    .split_once(char::is_whitespace)
                    .unwrap_or((text.trim(), ""));
                let variable = variable.trim_start_matches(['&', '.']).trim_start_matches('$');
                self.parameters
                    .push((variable.to_owned(), ty.to_owned(), text.trim().to_owned()));
            }
            "@return" => self.returns = Some((ty.to_owned(), text.trim().to_owned())),
            "@var" => self.ty = Some(ty.to_owned()),
            _ => self
                .tags
                .push((name.trim_start_matches('@').to_owned(), rest.to_owned())),
        }
    }

    /// The text of a tag.
    #[must_use]
    pub fn get(&self, tag: &str) -> Option<&str> {
        self.tags
            .iter()
            .find(|(name, _)| name == tag)
            .map(|(_, text)| text.as_str())
    }

    /// The type the comment gives to a parameter.
    #[must_use]
    pub fn parameter(&self, name: &str) -> Option<&(String, String, String)> {
        self.parameters.iter().find(|(p, _, _)| p == name)
    }

    /// The first sentence of the comment.
    #[must_use]
    pub fn first_sentence(&self) -> &str {
        let line = self.summary.lines().next().unwrap_or("");
        line.find(". ").map_or(line, |end| &line[..=end])
    }
}
