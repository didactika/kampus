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
// @package   kampus-sdk-tools
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A new plugin is the sample of its type with every name changed.

use kampus_plugin_host::Manifest;
use kampus_plugin_host::manifest::PluginType;
use kampus_sdk_tools::start::{New, Source, Unstarted};

/// A plugin to start.
fn new(kind: PluginType, name: &str) -> New {
    New {
        kind,
        name: name.to_owned(),
        title: "Class \"notes\"".to_owned(),
        publisher: "org.example.school".to_owned(),
        source: Source::Release("release/0.1.0".to_owned()),
    }
}

/// A file of a new plugin.
fn file(files: &[(String, String)], path: &str) -> String {
    files.iter().find(|(p, _)| p == path).unwrap().1.clone()
}

#[test]
fn nothing_of_the_sample_is_left_but_its_code() {
    for (kind, sample, called) in [
        (PluginType::Widget, "widget_reminders", "Recordatorios"),
        (PluginType::Local, "local_suggestions", "Sugerencias"),
    ] {
        let files = new(kind, "class_notes").files().unwrap();
        let manifest = Manifest::parse(&file(&files, "kampus-plugin.toml")).unwrap();
        assert_eq!(manifest.component(), format!("{}_class_notes", kind.as_str()));
        assert_eq!(manifest.plugin.id, "org.example.school.class_notes");
        assert_eq!(manifest.plugin.publisher, "org.example.school");
        for (path, content) in &files {
            assert!(!content.contains(sample), "{path}");
            assert!(
                !content.contains("Knowledge Academic"),
                "{path} keeps the notice of Kampus"
            );
        }
        let waits = file(&files, "tests/plugin.rs").contains(called);
        assert!(!waits, "its tests wait for the name of the sample");
        let texts: serde_json::Value = serde_json::from_str(&file(&files, "strings/es.json")).unwrap();
        assert_eq!(texts[format!("{}.name", manifest.component())], "Class \"notes\"");
        assert!(file(&files, "src/lib.rs").starts_with("//! "));
    }
}

#[test]
fn it_takes_the_kit_from_a_release_or_from_a_folder() {
    let mut plugin = new(PluginType::Widget, "notes");
    let released = file(&plugin.files().unwrap(), "Cargo.toml");
    assert!(released.contains(
        r#"kampus-sdk = { git = "https://github.com/didactika/kampus", branch = "release/0.1.0" }"#
    ));
    plugin.source = Source::Folder("/work".into());
    let near = file(&plugin.files().unwrap(), "Cargo.toml");
    assert!(near.contains("kampus-sdk = { path = ") && near.contains("sdk-tools"));
}

#[test]
fn a_name_no_campus_takes_a_type_without_sample_and_a_folder_in_use_are_refused() {
    assert!(matches!(
        new(PluginType::Widget, "Class Notes").files(),
        Err(Unstarted::Refused(_))
    ));
    assert!(matches!(
        new(PluginType::Theme, "notes").files(),
        Err(Unstarted::Type(_))
    ));
    let folder = tempfile::tempdir().unwrap();
    assert!(matches!(
        new(PluginType::Widget, "notes").write(folder.path()),
        Err(Unstarted::Taken(_))
    ));
    let folder = folder.path().join("widget_notes");
    new(PluginType::Widget, "notes").write(&folder).unwrap();
    assert!(folder.join("strings/en.json").is_file() && folder.join(".gitignore").is_file());
}
