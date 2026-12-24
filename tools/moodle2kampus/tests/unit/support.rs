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

//! What the tests share: the invented plugins, and plugins of a few lines written in the test.

use std::path::PathBuf;

use moodle2kampus::analysis::{self, Analysis, Parsed};
use moodle2kampus::equivalence::Table;
use moodle2kampus::model::{Model, NoteState};
use moodle2kampus::source::{Limits, Source, SourceFile};
use moodle2kampus::translate;

/// The folder of an invented plugin.
pub(crate) fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// An invented plugin, read.
pub(crate) fn parsed(name: &str) -> Parsed {
    Parsed::new(Source::read(&fixture(name), Limits::default()).unwrap())
}

/// An invented plugin, analysed.
pub(crate) fn analysed(name: &str) -> Analysis {
    analysis::analyse(&parsed(name), &Table::load().unwrap()).unwrap()
}

/// A local plugin with only what a test gives: its files with their texts.
pub(crate) fn plugin(files: &[(&str, &str)]) -> Parsed {
    let mut all = vec![file(
        "version.php",
        "<?php $plugin->component = 'local_sample'; $plugin->version = 2026010100;",
    )];
    all.extend(files.iter().map(|(path, text)| file(path, text)));
    Parsed::new(Source::from_files("sample", all).unwrap())
}

/// A file in memory.
pub(crate) fn file(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: path.to_owned(),
        size: text.len() as u64,
        content: Some(text.as_bytes().to_vec()),
    }
}

/// The model of a plugin.
pub(crate) fn model_of(parsed: &Parsed, options: &translate::Options) -> Model {
    let equivalences = Table::load().unwrap();
    let analysis = analysis::analyse(parsed, &equivalences).unwrap();
    translate::translate(parsed, &analysis, &equivalences, options).unwrap()
}

/// The model of a local plugin with only what a test gives.
pub(crate) fn model(files: &[(&str, &str)]) -> Model {
    model_of(&plugin(files), &translate::Options::default())
}

/// Whether a note says something.
pub(crate) fn says(model: &Model, state: NoteState, text: &str) -> bool {
    model
        .notes
        .iter()
        .any(|n| n.state == state && (n.text.contains(text) || n.list.iter().any(|i| i.text.contains(text))))
}

/// The tables of a plugin written as XML: each one with its fields, its keys and its indexes.
pub(crate) fn tables(tables: &[(&str, &str)]) -> String {
    let tables: Vec<String> = tables
        .iter()
        .map(|(name, inside)| format!("<TABLE NAME=\"{name}\" COMMENT=\"\">{inside}</TABLE>"))
        .collect();
    format!(
        "<?xml version=\"1.0\"?><XMLDB PATH=\"local/sample/db\" VERSION=\"1\"><TABLES>{}</TABLES></XMLDB>",
        tables.concat()
    )
}
