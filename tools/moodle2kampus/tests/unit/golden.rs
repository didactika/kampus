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

//! The three invented plugins, converted: each file is compared with the one kept in `tests/expected`, where the native
//! plugins are crates of the build, so that they are compiled, linted and tested with it. `MOODLE2KAMPUS_UPDATE=1` keeps
//! what the converter writes now.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use moodle2kampus::analysis;
use moodle2kampus::conversion;
use moodle2kampus::equivalence::Table;
use moodle2kampus::model::Model;
use moodle2kampus::write::{self, Files, Form, Written};
use moodle2kampus::{report, translate};

use crate::support::{fixture, parsed};

/// The plugins.
const PLUGINS: [&str; 3] = ["local_loans", "block_notice", "mod_checklist"];

/// The model of a plugin.
fn model(plugin: &str) -> Model {
    let parsed = parsed(plugin);
    let equivalences = Table::load().unwrap();
    let analysis = analysis::analyse(&parsed, &equivalences).unwrap();
    translate::translate(&parsed, &analysis, &equivalences, &translate::Options::default()).unwrap()
}

/// A plugin written in a form.
fn written(model: &Model, form: Form) -> Written {
    let options = write::Options {
        form,
        kampus: "../../../../../..".to_owned(),
        date: "2026-12-24".to_owned(),
        ..write::Options::default()
    };
    write::write(model, &options).unwrap()
}

/// The folder of what is expected.
fn expected(part: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/expected")
        .join(part)
}

/// The files under a folder, by path.
pub(crate) fn kept(folder: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(inside) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&inside) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path
                    .strip_prefix(folder)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
                found.insert(name, text);
            }
        }
    }
    found
}

/// Compares some files with those kept, or keeps them.
pub(crate) fn compare(part: &str, files: &Files) {
    let folder = expected(part);
    if std::env::var_os("MOODLE2KAMPUS_UPDATE").is_some() {
        if folder.exists() {
            std::fs::remove_dir_all(&folder).unwrap();
        }
        files.save(&folder).unwrap();
        return;
    }
    let kept = kept(&folder);
    let now: BTreeMap<String, String> = files.iter().map(|(p, t)| (p.to_owned(), t.to_owned())).collect();
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        now.keys().collect::<Vec<_>>(),
        "the files of {part}"
    );
    let differ: Vec<String> = now
        .into_iter()
        .filter(|(path, text)| kept[path] != *text)
        .map(|(path, text)| format!("{part}/{path} is not as it was kept:\n{text}"))
        .collect();
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

#[test]
fn each_plugin_has_the_model_that_was_kept() {
    for plugin in PLUGINS {
        let mut files = Files::default();
        let model = serde_json::to_string_pretty(&model(plugin)).unwrap() + "\n";
        files.add("model.json", model);
        compare(&format!("model/{plugin}"), &files);
    }
}

#[test]
fn each_plugin_is_written_as_the_crate_that_was_kept() {
    for plugin in PLUGINS.into_iter().chain(["local_traps"]) {
        let model = model(plugin);
        let mut written = written(&model, Form::Native);
        if !written.notes.is_empty() {
            let notes = serde_json::to_string_pretty(&written.notes).unwrap() + "\n";
            written.beside.add("notes.json", notes);
        }
        compare(&format!("native/{}", model.identity.component), &written.plugin);
        compare(
            &format!("beside/native/{}", model.identity.component),
            &written.beside,
        );
    }
}

#[test]
fn the_plugins_a_campus_installs_are_written_as_they_were_kept() {
    for plugin in ["local_loans", "block_notice"] {
        let model = model(plugin);
        let mut written = written(&model, Form::Installable);
        let notes = serde_json::to_string_pretty(&written.notes).unwrap() + "\n";
        written.beside.add("notes.json", notes);
        compare(
            &format!("installable/{}", model.identity.component),
            &written.plugin,
        );
        compare(
            &format!("beside/installable/{}", model.identity.component),
            &written.beside,
        );
    }
}

#[test]
fn each_plugin_has_the_report_that_was_kept() {
    for plugin in PLUGINS {
        for (form, name) in [(Form::Native, "native"), (Form::Installable, "installable")] {
            let options = conversion::Options {
                write: write::Options {
                    form,
                    date: "2026-12-24".to_owned(),
                    ..write::Options::default()
                },
                ..conversion::Options::default()
            };
            let done = conversion::convert(&fixture(plugin), &options).unwrap();
            let mut files = Files::default();
            files.add("report.md", report::markdown(&done.report));
            compare(&format!("report/{name}/{plugin}"), &files);
        }
    }
}
