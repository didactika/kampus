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

//! An installable plugin: what its manifest says and what it cannot say.

use kampus_plugin_host::manifest::Manifest;
use moodle2kampus::write::{self, Form, Options, Written};

use crate::support::{model, tables};

/// A plugin written as an installable one.
fn written(files: &[(&str, &str)]) -> Written {
    let options = Options {
        form: Form::Installable,
        publisher: "org.example.workshop".to_owned(),
        ..Options::default()
    };
    write::write(&model(files), &options).unwrap()
}

/// The manifest of a plugin, read again: by the host, which refuses what is not right, and as it is written.
fn manifest(written: &Written) -> toml::Table {
    Manifest::parse(written.plugin.get("kampus-plugin.toml").unwrap()).unwrap();
    written.plugin.get("kampus-plugin.toml").unwrap().parse().unwrap()
}

#[test]
fn the_manifest_says_who_it_is_and_asks_only_for_what_it_uses() {
    let empty = manifest(&written(&[]));
    assert_eq!(
        empty["plugin"]["id"].as_str(),
        Some("org.example.workshop.local_sample")
    );
    assert_eq!(empty["plugin"]["type"].as_str(), Some("local"));
    assert!(!empty.contains_key("capabilities"));
    let xml = tables(&[(
        "local_sample_note",
        r#"<FIELDS><FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="courseid" TYPE="int" LENGTH="10" NOTNULL="true"/></FIELDS>"#,
    )]);
    let keeps = manifest(&written(&[("db/install.xml", &xml)]));
    let asked: Vec<&String> = keeps["capabilities"].as_table().unwrap().keys().collect();
    assert_eq!(asked, ["read:courses", "storage"]);
    let columns = keeps["migrations"][0]["tables"][0]["columns"].as_array().unwrap();
    assert_eq!(columns[1]["type"].as_str(), Some("course"));
}

#[test]
fn what_an_installed_plugin_may_not_refer_to_is_told() {
    let xml = tables(&[(
        "local_sample_note",
        r#"<FIELDS><FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="groupid" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="picture" TYPE="binary" NOTNULL="false"/></FIELDS>"#,
    )]);
    let written = written(&[("db/install.xml", &xml)]);
    let columns = manifest(&written)["migrations"][0]["tables"][0]["columns"].clone();
    let columns = columns.as_array().unwrap();
    assert_eq!(columns.len(), 2);
    assert_eq!(columns[1]["type"].as_str(), Some("uuid"));
    let said = |text: &str| {
        written
            .notes
            .iter()
            .any(|n| n.text.contains(text) || n.list.iter().any(|i| i.text.contains(text)))
    };
    assert!(said("note.group_id: courses.group"));
    assert!(said("These keep bytes"));
}

#[test]
fn a_type_a_campus_does_not_install_yet_is_told() {
    let version = "<?php $plugin->component = 'mod_board'; $plugin->version = 1;";
    let written = written(&[("version.php", version)]);
    assert!(written.notes.iter().any(|n| {
        n.text
            .contains("does not install plugins of the type activity yet")
    }));
}

#[test]
fn what_a_host_would_refuse_is_written_another_way_and_told() {
    let xml = tables(&[(
        "local_sample_note",
        r#"<FIELDS><FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="parent" TYPE="int" LENGTH="10" NOTNULL="false"/>
           <FIELD NAME="a" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="b" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="c" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="d" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="e" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="f" TYPE="int" LENGTH="10" NOTNULL="true"/>
           <FIELD NAME="points" TYPE="number" LENGTH="10" DECIMALS="2" NOTNULL="true" DEFAULT="1"/></FIELDS>
           <KEYS><KEY NAME="parent" TYPE="foreign" FIELDS="parent" REFTABLE="local_sample_note" REFFIELDS="id"/></KEYS>
           <INDEXES><INDEX NAME="all" UNIQUE="false" FIELDS="a, b, c, d, e, f"/></INDEXES>"#,
    )]);
    let written = written(&[
        ("db/install.xml", &xml),
        (
            "db/tasks.php",
            "<?php $tasks = [
                ['classname' => 'local_sample\\task\\send', 'minute' => '*'],
                ['classname' => 'local_sample\\task\\sweep', 'minute' => '*/2', 'hour' => '4'],
            ];",
        ),
    ]);
    let manifest = manifest(&written);
    let schedules: Vec<&str> = manifest["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j["schedule"].as_str().unwrap())
        .collect();
    assert_eq!(schedules, ["*/5 * * * *", "*/5 4 * * *"]);
    let said = |text: &str| {
        written
            .notes
            .iter()
            .any(|n| n.text.contains(text) || n.list.iter().any(|i| i.text.contains(text)))
    };
    assert!(said("note.parent_id: note"));
    assert!(said("note.points"));
    assert!(said("looked up by a, b, c, d, e, f at once"));
}
