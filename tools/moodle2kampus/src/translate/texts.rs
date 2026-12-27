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

//! From the texts of each language to `strings/<language>.json`: the names of values between braces, the plurals by their
//! number, and the texts the platform asks of every plugin under the keys it looks for.

use std::collections::{BTreeMap, BTreeSet};

use super::Context;
use crate::model::{Note, name};
use crate::php::{Resolver, Value};

/// The texts of a plugin while its translators name them.
#[derive(Debug, Default)]
pub(super) struct Texts {
    /// The texts of the plugin, by language and key, in the order of the file.
    sources: BTreeMap<String, Vec<(String, String)>>,
    /// The key each text goes to.
    names: BTreeMap<String, Vec<String>>,
    /// The texts of now that have no source, in English.
    made: BTreeMap<String, String>,
    /// The keys that are left out.
    forgotten: BTreeSet<String>,
}

/// Keys the platform asked for and nobody reads now.
const UNUSED: &[&str] = &[
    "cachedef_",
    "privacy:metadata",
    "messageprovider:",
    "pluginadministration",
    "modulenameplural",
];

impl Texts {
    /// Reads the texts of every language.
    pub(super) fn read(context: &mut Context<'_>) -> Self {
        let mut texts = Self::default();
        let parsed = context.parsed;
        let end = context.analysis.plugin.strings_path("");
        let end = end.trim_start_matches("lang/").to_owned();
        for (path, file) in &parsed.php {
            let Some(rest) = path.strip_prefix("lang/") else {
                continue;
            };
            let Some(language) = rest.strip_suffix(&end) else {
                continue;
            };
            let Some(language) = language_now(language) else {
                context.notes.push(Note::left(
                    path,
                    0,
                    format!(
                        "{language} is not a language of Kampus but a variant of one: its texts are left out."
                    ),
                ));
                continue;
            };
            let mut resolver = Resolver::default();
            resolver.follow(&file.statements);
            let found = resolver.variables.get("string").map_or_default(|list| {
                list.items()
                    .iter()
                    .filter_map(|(key, value)| match value {
                        Value::Text(text) => Some((key.clone(), text.clone())),
                        _ => None,
                    })
                    .collect()
            });
            texts.sources.insert(language, found);
        }
        texts
    }

    /// The text of a key in English.
    pub(super) fn english(&self, key: &str) -> Option<String> {
        let texts = self.sources.get("en")?;
        texts
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, text)| without_tags(text).0)
    }

    /// Names the text of a key; `otherwise` is its text in English when the plugin has none.
    pub(super) fn name(&mut self, key: &str, now: &str, otherwise: &str) {
        let there = self
            .sources
            .get("en")
            .is_some_and(|texts| texts.iter().any(|(k, _)| k == key));
        if there {
            let names = self.names.entry(key.to_owned()).or_default();
            if !names.iter().any(|n| n == now) {
                names.push(now.to_owned());
            }
        } else {
            self.make(now, otherwise);
        }
    }

    /// Adds a text the plugin did not have.
    pub(super) fn make(&mut self, now: &str, text: &str) {
        self.made.entry(now.to_owned()).or_insert_with(|| text.to_owned());
    }

    /// Leaves a text out.
    pub(super) fn forget(&mut self, key: &str) {
        self.forgotten.insert(key.to_owned());
    }

    /// The keys that are a number of things: the one of one thing, by its own key and that of many.
    fn plurals(&self) -> BTreeMap<String, String> {
        let Some(english) = self.sources.get("en") else {
            return BTreeMap::new();
        };
        let mut found = BTreeMap::new();
        for (key, text) in english {
            for ending in ["_plural", "plural", "_many", "s"] {
                let many = format!("{key}{ending}");
                let counted = |t: &str| t.contains("{$a}");
                if counted(text) && english.iter().any(|(k, t)| *k == many && counted(t)) {
                    found.insert(key.clone(), many);
                    break;
                }
            }
        }
        found
    }

    /// Writes the texts, with the name of the component before each key, and the key each had.
    pub(super) fn write(self, context: &mut Context<'_>, component: &str) -> Written {
        let plurals = self.plurals();
        let many: BTreeSet<&String> = plurals.values().collect();
        let mut keys: BTreeMap<String, String> = BTreeMap::new();
        let mut strings: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut marked: Vec<String> = Vec::new();
        for (language, texts) in &self.sources {
            let entry = strings.entry(language.clone()).or_default();
            for (key, text) in texts {
                if self.forgotten.contains(key) {
                    continue;
                }
                let named = self.names.get(key);
                if named.is_none() && UNUSED.iter().any(|start| key.starts_with(start)) {
                    continue;
                }
                let one = plurals.contains_key(key);
                let single = if many.contains(key) {
                    plurals.iter().find(|(_, m)| *m == key).map(|(k, _)| k.clone())
                } else {
                    None
                };
                let base = name::snake(single.as_ref().unwrap_or(key));
                let targets = named.cloned().unwrap_or_else(|| {
                    vec![if single.is_some() {
                        format!("{base}.other")
                    } else if one {
                        format!("{base}.one")
                    } else {
                        base.clone()
                    }]
                });
                let (clean, had) = without_tags(text);
                if had && language == "en" {
                    marked.push(key.clone());
                }
                let clean = values(&clean, if one || single.is_some() { "n" } else { "value" });
                for target in targets {
                    entry.insert(format!("{component}.{target}"), clean.clone());
                }
                let now = named.and_then(|n| n.first().cloned()).unwrap_or(base);
                keys.insert(key.clone(), format!("{component}.{now}"));
            }
        }
        let english = strings.entry("en".to_owned()).or_default();
        for (key, text) in &self.made {
            english
                .entry(format!("{component}.{key}"))
                .or_insert_with(|| text.clone());
        }
        if !marked.is_empty() {
            context.notes.push(Note::check(
                &context.analysis.plugin.strings_path("en"),
                0,
                format!("These texts had HTML, which is taken out: {}.", marked.join(", ")),
            ));
        }
        let missing: Vec<(String, usize)> = strings
            .iter()
            .filter(|(language, _)| *language != "en")
            .map(|(language, texts)| {
                let lacking = strings["en"].keys().filter(|k| !texts.contains_key(*k)).count();
                (language.clone(), lacking)
            })
            .filter(|(_, count)| *count > 0)
            .collect();
        for (language, count) in missing {
            context.notes.push(Note::to_do(
                &context.analysis.plugin.strings_path(&language.replace('-', "_").to_ascii_lowercase()),
                0,
                if count == 1 {
                    format!("1 text is not in {language}: it is read in English until somebody writes it.")
                } else {
                    format!(
                        "{count} texts are not in {language}: they are read in English until somebody writes them."
                    )
                },
            ));
        }
        (strings, keys)
    }
}

/// A language as Kampus writes it: `pt-BR` for `pt_br`; none for a variant that is not of a place.
fn language_now(language: &str) -> Option<String> {
    let base = |text: &str| (2..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_lowercase());
    match language.split_once('_') {
        None => base(language).then(|| language.to_owned()),
        Some((start, place))
            if base(start) && place.len() == 2 && place.bytes().all(|b| b.is_ascii_alphabetic()) =>
        {
            Some(format!("{start}-{}", place.to_ascii_uppercase()))
        }
        Some(_) => None,
    }
}

/// The texts by language and key, and the key each text of the plugin has now.
pub(super) type Written = (
    BTreeMap<String, BTreeMap<String, String>>,
    BTreeMap<String, String>,
);

/// A text with its values written as Kampus does: `{$a}` is `alone`, and `{$a->name}` is `{name}`.
pub(super) fn values(text: &str, alone: &str) -> String {
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{$a") {
        written.push_str(&rest[..start]);
        let after = &rest[start + 3..];
        let Some(end) = after.find('}') else {
            written.push_str(&rest[start..]);
            return written;
        };
        let inside = after[..end]
            .trim_start_matches("->")
            .trim_matches(['[', ']', '\'']);
        let named = if inside.is_empty() {
            alone.to_owned()
        } else {
            name::snake(inside)
        };
        written.push('{');
        written.push_str(&named);
        written.push('}');
        rest = &after[end + 1..];
    }
    written.push_str(rest);
    written
}

/// Where a mark of HTML ends, which is not at the arrow of a value inside it.
fn closing(mark: &str) -> Option<usize> {
    mark.match_indices('>')
        .map(|(at, _)| at)
        .find(|at| !mark[..*at].ends_with("$a-"))
}

/// A text without the marks of HTML, and whether it had any.
fn without_tags(text: &str) -> (String, bool) {
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    let mut had = false;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let opens = after.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/');
        if let (true, Some(end)) = (opens, closing(after)) {
            clean.push_str(&rest[..start]);
            let tag = &after[..end];
            if ["br", "p", "/p", "li", "/li", "div", "/div"]
                .iter()
                .any(|t| tag.trim_end_matches(['/', ' ']) == *t)
                && !clean.is_empty()
                && !clean.ends_with(' ')
            {
                clean.push(' ');
            }
            had = true;
            rest = &after[end + 1..];
        } else {
            clean.push_str(&rest[..=start]);
            rest = after;
        }
    }
    clean.push_str(rest);
    if had {
        (clean.trim().to_owned(), true)
    } else {
        (clean, false)
    }
}
