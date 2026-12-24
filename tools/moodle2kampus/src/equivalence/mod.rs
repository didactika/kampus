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

//! What each part of the platform a plugin comes from is in Kampus: a table of ours, kept as data in
//! `equivalences.toml`, so it grows without touching the code.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::failure::{Failure, Result};

/// How much of the work an equivalence leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The same thing with another name.
    Direct,
    /// The same purpose, done another way.
    Adapted,
    /// A person decides.
    Manual,
    /// Kampus does not have it, or does not need it.
    None,
}

impl State {
    /// Every state.
    pub const ALL: [Self; 4] = [Self::Direct, Self::Adapted, Self::Manual, Self::None];

    /// Its name in the data and the reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Adapted => "adapted",
            Self::Manual => "manual",
            Self::None => "none",
        }
    }
}

/// An equivalence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Equivalence {
    /// What the plugin uses: `name()` for a call, `name` for a class or a global, `callback:name` for a function
    /// the platform calls, `event:class` for an event it publishes and `script:name` for a module of the browser; `*`
    /// stands for anything.
    pub source: String,
    /// What it is in Kampus; empty when there is nothing.
    pub target: String,
    /// How much of the work it leaves.
    pub state: State,
    /// What to know when changing one for the other.
    #[serde(default)]
    pub note: String,
    /// What people have no more when a plugin used it, for whoever does not program; empty when they lose nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lost: String,
    /// For an event, the field of the payload that says each of the properties it had.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub carries: BTreeMap<String, String>,
}

/// The file of the table.
#[derive(Debug, Deserialize)]
struct Data {
    /// Its areas.
    area: Vec<Area>,
}

/// The equivalences of an area.
#[derive(Debug, Deserialize)]
struct Area {
    /// Its name.
    name: String,
    /// Its equivalences; the first that fits is taken, those without `*` before the others.
    apis: Vec<Equivalence>,
}

/// The table.
#[derive(Debug)]
pub struct Table {
    /// Every equivalence with its area, in the order of the file.
    rows: Vec<(String, Equivalence)>,
    /// The position of those without `*`, by their source in lower case.
    exact: BTreeMap<String, usize>,
    /// The functions PHP brings.
    functions: BTreeSet<&'static str>,
    /// The classes PHP brings.
    classes: BTreeSet<&'static str>,
}

impl Table {
    /// The table of the converter.
    ///
    /// # Errors
    ///
    /// When its data is broken.
    pub fn load() -> Result<Self> {
        let data: Data = toml::from_str(include_str!("../../equivalences.toml"))
            .map_err(|e| Failure::at("equivalences.toml", e))?;
        let rows: Vec<(String, Equivalence)> = data
            .area
            .into_iter()
            .flat_map(|area| area.apis.into_iter().map(move |api| (area.name.clone(), api)))
            .collect();
        let mut exact = BTreeMap::new();
        for (position, (_, row)) in rows.iter().enumerate() {
            if !row.source.contains('*') {
                exact.entry(row.source.to_ascii_lowercase()).or_insert(position);
            }
        }
        Ok(Self {
            rows,
            exact,
            functions: include_str!("../../data/php-functions.txt")
                .split_whitespace()
                .collect(),
            classes: include_str!("../../data/php-classes.txt")
                .split_whitespace()
                .collect(),
        })
    }

    /// Every equivalence with its area.
    #[must_use]
    pub fn rows(&self) -> &[(String, Equivalence)] {
        &self.rows
    }

    /// Whether PHP itself brings a function.
    #[must_use]
    pub fn is_php_function(&self, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        self.functions.contains(name.as_str()) || (name.starts_with("image") && name.len() > 5)
    }

    /// Whether PHP itself brings a class.
    #[must_use]
    pub fn is_php_class(&self, name: &str) -> bool {
        self.classes
            .contains(name.trim_start_matches('\\').to_ascii_lowercase().as_str())
    }

    /// The equivalence of something as the table writes it.
    #[must_use]
    pub fn find(&self, used: &str) -> Option<&Equivalence> {
        let used = used.to_ascii_lowercase();
        if let Some(position) = self.exact.get(&used) {
            return self.rows.get(*position).map(|(_, row)| row);
        }
        self.rows
            .iter()
            .map(|(_, row)| row)
            .find(|row| row.source.contains('*') && fits(&row.source.to_ascii_lowercase(), &used))
    }

    /// The equivalence of a call of a function.
    #[must_use]
    pub fn function(&self, name: &str) -> Option<&Equivalence> {
        self.find(&format!("{name}()"))
    }

    /// The equivalence of a call of a method of a class or of a global; that of the class when it has none.
    #[must_use]
    pub fn method(&self, class: &str, name: &str) -> Option<&Equivalence> {
        let separator = if class.starts_with('$') { "->" } else { "::" };
        self.find(&format!("{class}{separator}{name}()"))
            .or_else(|| self.find(class))
    }
}

/// Whether a name fits a pattern where `*` stands for anything.
fn fits(pattern: &str, name: &str) -> bool {
    let mut pieces = pattern.split('*');
    let first = pieces.next().unwrap_or("");
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut pieces = pieces.peekable();
    if pieces.peek().is_none() {
        return rest.is_empty();
    }
    while let Some(piece) = pieces.next() {
        if pieces.peek().is_none() {
            let call = piece.ends_with("()");
            return rest.ends_with(piece) && (call || !rest.ends_with("()"));
        }
        match rest.find(piece) {
            Some(found) => rest = rest.get(found + piece.len()..).unwrap_or(""),
            None => return false,
        }
    }
    true
}
