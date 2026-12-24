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

//! What a plugin is and what it uses, read from its files without running them.

mod plugin;
mod role;
mod script;
mod symbols;
mod text;
mod uses;

use std::collections::BTreeMap;

use serde::Serialize;

pub use plugin::{Dependency, Kind, Plugin, Target, TargetState};
pub use role::{Language, Role};
pub use symbols::{ClassSymbol, FunctionSymbol};
pub use text::render;
pub use uses::{Place, Use};

use crate::equivalence::Table;
use crate::failure::Result;
use crate::php::{self, PhpFile};
use crate::source::Source;

/// A file of the plugin, with what it is for.
#[derive(Debug, Clone, Serialize)]
pub struct FileReport {
    /// Its path.
    pub path: String,
    /// What it is for.
    pub role: Role,
    /// What it is written in.
    pub language: Language,
    /// Its size, in bytes.
    pub bytes: u64,
    /// Its lines, for texts.
    pub lines: usize,
    /// The lines its parser did not understand.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub broken_lines: Vec<usize>,
}

/// What is known of a plugin.
#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    /// What it says of itself.
    pub plugin: Plugin,
    /// Its files.
    pub files: Vec<FileReport>,
    /// Its functions.
    pub functions: Vec<FunctionSymbol>,
    /// Its classes.
    pub classes: Vec<ClassSymbol>,
    /// What it uses of the platform.
    pub uses: Vec<Use>,
    /// How many calls it makes to PHP itself.
    pub php_calls: usize,
    /// What was left out of its files.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<String>,
}

/// A plugin read, with the trees of its PHP.
#[derive(Debug)]
pub struct Parsed {
    /// Its files.
    pub source: Source,
    /// The trees of its PHP, by path.
    pub php: BTreeMap<String, PhpFile>,
}

impl Parsed {
    /// Reads the PHP of a plugin.
    #[must_use]
    pub fn new(source: Source) -> Self {
        let php = source
            .files
            .iter()
            .filter(|f| role::language(&f.path) == Language::Php)
            .filter_map(|f| f.text().map(|text| (f.path.clone(), php::parse(&text))))
            .collect();
        Self { source, php }
    }
}

/// Analyses a plugin.
///
/// # Errors
///
/// When its version file says nothing the converter can use.
pub fn analyse(parsed: &Parsed, table: &Table) -> Result<Analysis> {
    let plugin = plugin::read(parsed)?;
    let vendored = role::vendored(&parsed.source);
    let files: Vec<FileReport> = parsed
        .source
        .files
        .iter()
        .map(|file| {
            let language = role::language(&file.path);
            FileReport {
                role: role::of(&file.path, &plugin, &vendored),
                language,
                bytes: file.size,
                lines: if language == Language::Binary {
                    0
                } else {
                    file.text().map_or(0, |t| t.lines().count())
                },
                broken_lines: parsed
                    .php
                    .get(&file.path)
                    .map_or_default(|p| p.broken_lines.clone()),
                path: file.path.clone(),
            }
        })
        .collect();
    let (functions, classes) = symbols::read(parsed, &plugin, &files);
    let (uses, php_calls) = uses::read(parsed, &files, &functions, &classes, table);
    Ok(Analysis {
        plugin,
        files,
        functions,
        classes,
        uses,
        php_calls,
        skipped: parsed.source.skipped.clone(),
    })
}
