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

//! What an activity keeps goes with its course modules: which tables, whose rows they are, what the row of a course
//! module follows, and what is told when a table cannot be tied to one.

use moodle2kampus::model::{Model, Note, NoteState};
use moodle2kampus::source::Source;
use moodle2kampus::write::{self, Written};
use moodle2kampus::{analysis::Parsed, translate};

use crate::support::{file, model_of, tables};

/// The field every table has.
const ID: &str = r#"<FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true" SEQUENCE="true"/>"#;

/// A field that names a row.
fn row(name: &str) -> String {
    format!(r#"<FIELD NAME="{name}" TYPE="int" LENGTH="10" NOTNULL="true"/>"#)
}

/// An activity called `board` with some tables, each with its fields, and the file of its form when it has one.
fn board(of: &[(&str, String)], form: Option<&str>) -> Model {
    let of: Vec<(&str, String)> = of
        .iter()
        .map(|(name, fields)| (*name, format!("<FIELDS>{ID}{fields}</FIELDS><KEYS></KEYS>")))
        .collect();
    let of: Vec<(&str, &str)> = of.iter().map(|(name, inside)| (*name, inside.as_str())).collect();
    let mut files = vec![
        file(
            "version.php",
            "<?php $plugin->component = 'mod_board'; $plugin->version = 2026010100;",
        ),
        file("db/install.xml", &tables(&of)),
    ];
    files.extend(form.map(|text| file("mod_form.php", text)));
    let parsed = Parsed::new(Source::from_files("board", files).unwrap());
    model_of(&parsed, &translate::Options::default())
}

/// The activity as a crate.
fn native(model: &Model) -> Written {
    write::write(model, &write::Options::default()).unwrap()
}

/// What is declared of its rows, without the spaces of its form.
fn kept(written: &Written) -> String {
    let text = written.plugin.get("src/db/kept.rs").unwrap();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a note says something.
fn says(notes: &[Note], state: NoteState, text: &str) -> bool {
    notes.iter().any(|n| n.state == state && n.text.contains(text))
}

#[test]
fn the_row_of_a_course_module_names_it_and_follows_its_title_and_its_settings() {
    let name = r#"<FIELD NAME="name" TYPE="char" LENGTH="100" NOTNULL="true"/>"#;
    let lanes = r#"<FIELD NAME="lanes" TYPE="int" LENGTH="4" NOTNULL="true"/>"#;
    let code = r#"<FIELD NAME="code" TYPE="char" LENGTH="20" NOTNULL="true"/>"#;
    let form = "<?php class mod_board_mod_form extends moodleform_mod { function definition() { $mform = $this->_form;
        $mform->addElement('text', 'lanes', 'Lanes'); $mform->setType('lanes', PARAM_INT); } }";
    let model = board(
        &[("board", format!("{}{name}{lanes}{code}", row("course")))],
        Some(form),
    );
    let table = &model.tables[0];
    assert!(table.unique.contains(&vec!["course_module_id".to_owned()]));
    let module = table.column("course_module_id").unwrap();
    assert!(module.reference.as_ref().is_some_and(|r| r.cascade) && !module.nullable);
    let written = native(&model);
    let kept = kept(&written);
    for expected in [
        r#"("name", Follows::Title(100))"#,
        r#"("lanes", Follows::Setting("lanes"))"#,
        r#"starts: &[("lanes", "0"), ("code", "")]"#,
    ] {
        assert!(kept.contains(expected), "{expected} in {kept}");
    }
    let declared = written.plugin.get("src/settings/activities.rs").unwrap();
    assert!(declared.contains("created: Some(|change| KEPT.created(change))"));
    assert!(
        !declared.contains("reset:"),
        "nobody does anything in it that is kept"
    );
}

#[test]
fn what_people_did_is_what_names_them_and_not_who_wrote_it() {
    let model = board(
        &[
            ("board", row("course")),
            ("board_card", format!("{}{}", row("boardid"), row("usermodified"))),
            ("board_vote", format!("{}{}", row("cardid"), row("userid"))),
            ("board_reply", row("voteid")),
        ],
        None,
    );
    let written = native(&model);
    let kept = kept(&written);
    for expected in [
        r#"name: "card", by: "board_id", people: false"#,
        r#"KeptColumn::of("modified_by", Holds::Author)"#,
        r#"name: "vote", by: "card_id", people: true"#,
        r#"name: "reply", by: "vote_id", people: true"#,
    ] {
        assert!(kept.contains(expected), "{expected} in {kept}");
    }
    assert!(says(&written.notes, NoteState::Check, "The rows of vote, reply"));
}

#[test]
fn a_table_that_names_no_course_module_is_told() {
    let model = board(
        &[
            ("board", row("course")),
            (
                "board_palette",
                r#"<FIELD NAME="colour" TYPE="char" LENGTH="20" NOTNULL="true"/>"#.to_owned(),
            ),
        ],
        None,
    );
    let written = native(&model);
    assert!(!kept(&written).contains("palette"));
    assert!(says(
        &written.notes,
        NoteState::Do,
        "Nothing says which course module a row of palette goes with"
    ));
}

#[test]
fn rows_that_would_stay_without_their_course_module_are_taken_away_with_it() {
    let loose = r#"<FIELD NAME="boardid" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>"#;
    let model = board(
        &[("board", row("course")), ("board_note", loose.to_owned())],
        None,
    );
    let written = native(&model);
    let declared = written.plugin.get("src/settings/activities.rs").unwrap();
    assert!(declared.contains("deleted: Some(|change| KEPT.deleted(change))"));
}

#[test]
fn a_row_that_needs_what_nobody_says_is_not_made_alone() {
    let model = board(&[("board", format!("{}{}", row("course"), row("groupid")))], None);
    let written = native(&model);
    let declared = written.plugin.get("src/settings/activities.rs").unwrap();
    assert!(!declared.contains("created:"));
    assert!(says(
        &written.notes,
        NoteState::Do,
        "is not made with its course module"
    ));
}
