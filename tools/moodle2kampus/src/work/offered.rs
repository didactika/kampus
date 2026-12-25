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

//! What Kampus offers to a plugin and to its tests, as its crates declare it: how each thing is called and the types it
//! takes.

use std::collections::{BTreeSet, VecDeque};

use serde::Deserialize;

use super::{Declared, Helper};
use crate::failure::{Failure, Result};

/// What the build read of the crates.
const OFFERED: &str = include_str!(concat!(env!("OUT_DIR"), "/kampus.json"));

/// How many functions of one type are told when nobody says which one is needed.
const MOST: usize = 60;

/// How many types are told.
const TYPES: usize = 40;

/// How many functions of a type are told with it.
const FUNCTIONS: usize = 30;

/// The type of any JSON, which some crate of Kampus has for something else.
const JSON: &str = "Value";

/// The crates whose types are taken when several have one of the same name.
const FIRST: [&str; 3] = ["common", "module", "access"];

/// What the site for tests is called among the crates.
const SITE: &str = "tests";

/// A public function of a type of Kampus.
#[derive(Debug, Deserialize)]
struct Call {
    /// Its crate.
    #[serde(rename = "crate")]
    of: String,
    /// Its type; empty for a function of a module.
    #[serde(rename = "type")]
    kind: String,
    /// Its name.
    name: String,
    /// Its signature.
    signature: String,
    /// What it does.
    about: String,
}

/// A public type of Kampus.
#[derive(Debug, Deserialize)]
struct Type {
    /// Its crate.
    #[serde(rename = "crate")]
    of: String,
    /// Its name.
    name: String,
    /// Its declaration.
    text: String,
}

/// What Kampus offers.
#[derive(Debug, Deserialize)]
pub(super) struct Offered {
    /// Its functions.
    calls: Vec<Call>,
    /// Its types.
    types: Vec<Type>,
}

/// The words of a text that may name something.
pub(super) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
}

/// Whether a word may be the name of a type.
fn is_type(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
}

/// A function, as a package tells it.
fn told(call: &Call) -> Helper {
    let place = if call.kind.is_empty() {
        String::new()
    } else {
        format!("{}: ", call.kind)
    };
    Helper {
        signature: format!("{place}{}", call.signature),
        about: call.about.clone(),
        from: if call.of == SITE {
            String::new()
        } else {
            format!("kampus-{}", call.of)
        },
        waits: false,
    }
}

/// A type, as a package tells it.
fn shown(one: &Type) -> Declared {
    Declared {
        name: one.name.clone(),
        from: if one.of == SITE {
            String::new()
        } else {
            format!("kampus-{}", one.of)
        },
        text: one.text.clone(),
    }
}

impl Offered {
    /// What the crates offered when the converter was built.
    pub(super) fn load() -> Result<Self> {
        serde_json::from_str(OFFERED).map_err(|e| Failure::at("what Kampus offers", e))
    }

    /// How what an equivalence names is called: one function, or those of a type.
    pub(super) fn calls(&self, target: &str) -> Vec<Helper> {
        let mut found = Vec::new();
        for named in target.split([' ', ',', '(']) {
            let mut parts = named.rsplit("::");
            let (last, before) = (parts.next().unwrap_or_default(), parts.next());
            let kind = before.filter(|k| !k.starts_with("kampus_")).unwrap_or_default();
            let exact = self
                .calls
                .iter()
                .filter(|c| c.name == last && c.kind == kind && c.of != SITE);
            let exact = exact.filter(|c| {
                !kind.is_empty()
                    || last.contains('_')
                    || before
                        .is_some_and(|crate_| crate_.strip_prefix("kampus_") == Some(&c.of.replace('-', "_")))
            });
            let had = found.len();
            found.extend(exact.map(told));
            if found.len() == had && last.starts_with(|c: char| c.is_ascii_uppercase()) {
                found.extend(
                    self.calls
                        .iter()
                        .filter(|c| c.kind == last && c.of != SITE)
                        .take(MOST)
                        .map(told),
                );
            }
        }
        found
    }

    /// What the site for tests does.
    pub(super) fn site(&self) -> Vec<Helper> {
        self.calls.iter().filter(|c| c.of == SITE).map(told).collect()
    }

    /// What the site for tests gives.
    pub(super) fn given(&self) -> Vec<Declared> {
        self.types.iter().filter(|t| t.of == SITE).map(shown).collect()
    }

    /// The type a name says in some crate; nothing when several have one and none goes first.
    fn named(&self, name: &str, of: &str) -> Option<&Type> {
        let found: Vec<&Type> = self
            .types
            .iter()
            .filter(|t| t.name == name && t.of != SITE)
            .collect();
        let of_crate = |of: &str| found.iter().find(|t| t.of == of).copied();
        match found.as_slice() {
            _ if name == JSON => of_crate(of),
            [only] => Some(only),
            _ => of_crate(of).or_else(|| FIRST.iter().find_map(|first| of_crate(first))),
        }
    }

    /// The types of Kampus that some code names, each with its crate or none, and those they name in turn; with the
    /// functions of each one that the code does not tell.
    pub(super) fn types(&self, code: &[(String, String)]) -> Vec<Declared> {
        let mut found: Vec<Declared> = Vec::new();
        let mut seen = BTreeSet::new();
        let mut asked = BTreeSet::new();
        let mut wanted: VecDeque<(String, String, bool)> = code
            .iter()
            .flat_map(|(of, text)| text.lines().map(move |line| (of, line)))
            .filter(|(_, line)| !line.trim_start().starts_with("//"))
            .flat_map(|(of, line)| words(line).map(move |word| (of, word)))
            .filter(|&(of, word)| is_type(word) && asked.insert((of, word)))
            .map(|(of, word)| (of.clone(), word.to_owned(), true))
            .collect();
        while let Some((of, word, is_named)) = wanted.pop_front() {
            if found.len() == TYPES {
                continue;
            }
            let Some(one) = self.named(&word, &of) else {
                continue;
            };
            if !seen.insert((one.of.as_str(), one.name.as_str())) {
                continue;
            }
            let fields = one.text.lines().filter(|l| !l.trim_start().starts_with("//"));
            wanted.extend(
                fields
                    .flat_map(words)
                    .filter(|word| is_type(word))
                    .map(|word| (one.of.clone(), word.to_owned(), false)),
            );
            let is_told = |c: &Call| code.iter().any(|(_, text)| text.ends_with(&c.signature));
            found.push(if is_named {
                self.whole(one, FUNCTIONS, &is_told)
            } else {
                shown(one)
            });
        }
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found
    }

    /// A type with its functions, some at most and without those that are told already.
    fn whole(&self, one: &Type, most: usize, is_told: &dyn Fn(&Call) -> bool) -> Declared {
        let functions: Vec<String> = self
            .calls
            .iter()
            .filter(|c| c.of == one.of && c.kind == one.name && !is_told(c))
            .take(most)
            .map(|c| format!("    /// {}\n    {};\n", c.about, c.signature))
            .collect();
        let mut declared = shown(one);
        if !functions.is_empty() {
            let functions = functions.concat();
            declared.text = format!("{}\n\nimpl {} {{\n{functions}}}", declared.text, one.name);
        }
        declared
    }

    /// All that has a name: the types with their functions, and the functions.
    fn all(&self, name: &str) -> Vec<String> {
        let types = self.types.iter().filter(|t| t.name == name && t.of != SITE);
        let mut found: Vec<String> = types
            .map(|t| self.whole(t, usize::MAX, &|_| false))
            .map(|d| format!("// {}\n{}\n", d.from, d.text))
            .collect();
        let calls = self.calls.iter().filter(|c| c.name == name && c.of != SITE);
        found.extend(
            calls
                .map(told)
                .map(|h| format!("// {}\n/// {}\n{}\n", h.from, h.about, h.signature)),
        );
        found
    }
}

/// How what Kampus offers with some names is called, whatever crates have it.
///
/// # Errors
///
/// When nothing of Kampus that a plugin may ask for has one of the names.
pub fn offers(names: &[String]) -> Result<String> {
    let offered = Offered::load()?;
    let mut said = Vec::new();
    for name in names {
        let found = offered.all(name);
        if found.is_empty() {
            return Err(Failure::at(name, "nothing a plugin may ask for has this name"));
        }
        said.extend(found);
    }
    Ok(said.join("\n"))
}
