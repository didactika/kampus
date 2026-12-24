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

//! The changes of the tables: told when they are inside the first step, and steps of their own from a version on.

use moodle2kampus::model::{Model, NoteState};
use moodle2kampus::translate::Options;

use crate::support::{model_of, plugin, says, tables};

/// The tables as they are now.
fn install() -> String {
    let id = r#"<FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true" SEQUENCE="true"/>"#;
    tables(&[
        (
            "local_sample_note",
            &format!(
                "<FIELDS>{id}<FIELD NAME=\"title\" TYPE=\"char\" LENGTH=\"99\" NOTNULL=\"true\"/>\
                 <FIELD NAME=\"pinned\" TYPE=\"int\" LENGTH=\"1\" NOTNULL=\"true\" DEFAULT=\"0\"/></FIELDS>\
                 <INDEXES><INDEX NAME=\"t\" UNIQUE=\"false\" FIELDS=\"title\"/></INDEXES>"
            ),
        ),
        ("local_sample_tag", &format!("<FIELDS>{id}</FIELDS>")),
    ])
}

/// The changes of three versions.
const UPGRADE: &str = r"<?php
function xmldb_local_sample_upgrade($oldversion) {
    global $DB;
    $dbman = $DB->get_manager();
    if ($oldversion < 2026010200) {
        $table = new xmldb_table('local_sample_note');
        $field = new xmldb_field('pinned', XMLDB_TYPE_INTEGER, '1');
        $dbman->add_field($table, $field);
        upgrade_plugin_savepoint(true, 2026010200, 'local', 'sample');
    }
    if ($oldversion < 2026010300) {
        $table = new xmldb_table('local_sample_tag');
        $dbman->create_table($table);
        $table = new xmldb_table('local_sample_note');
        $index = new xmldb_index('t', XMLDB_INDEX_NOTUNIQUE, ['title']);
        $dbman->add_index($table, $index);
        $DB->set_field('local_sample_note', 'pinned', 0, []);
    }
    if ($oldversion < 2026010400) {
        $table = new xmldb_table('local_sample_note');
        $field = new xmldb_field('old');
        $dbman->drop_field($table, $field);
    }
    return true;
}";

/// The model, whose first step is of a version.
fn model(from: Option<i64>) -> Model {
    let xml = install();
    model_of(
        &plugin(&[("db/install.xml", &xml), ("db/upgrade.php", UPGRADE)]),
        &Options { from },
    )
}

#[test]
fn a_plugin_converted_for_the_first_time_has_one_step_and_tells_the_changes() {
    let model = model(None);
    assert_eq!((model.tables.len(), model.steps.len()), (2, 0));
    assert!(says(
        &model,
        NoteState::Check,
        "2026010200, 2026010300, 2026010400"
    ));
    assert!(says(&model, NoteState::Do, "Version 2026010300 changes rows"));
}

#[test]
fn a_plugin_converted_before_has_a_step_for_each_later_version() {
    let model = model(Some(2_026_010_100));
    let tables: Vec<&str> = model.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(tables, ["note"]);
    assert!(model.tables[0].column("pinned").is_none());
    assert_eq!(model.tables[0].indexes, [] as [Vec<String>; 0]);
    let versions: Vec<i64> = model.steps.iter().map(|s| s.version).collect();
    assert_eq!(versions, [2_026_010_200, 2_026_010_300]);
    assert_eq!(model.steps[0].columns[0].1.name, "pinned");
    assert_eq!(model.steps[1].tables[0].name, "tag");
    assert_eq!(
        model.steps[1].indexes,
        [("note".to_owned(), vec!["title".to_owned()])]
    );
    assert!(says(
        &model,
        NoteState::Do,
        "Version 2026010400 makes a change with no step of its own"
    ));
}

#[test]
fn the_versions_before_it_stay_in_the_first_step() {
    let model = model(Some(2_026_010_200));
    assert!(model.tables[0].column("pinned").is_some());
    assert_eq!(model.steps.len(), 1);
}
