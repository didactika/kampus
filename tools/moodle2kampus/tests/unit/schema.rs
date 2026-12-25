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

//! The tables: identifiers, instants, yes or no, foreign keys and natural keys.

use moodle2kampus::model::{Column, ColumnDefault, ColumnKind, NoteState};
use moodle2kampus::write;

use crate::support::{model, says, tables};

/// The field every table has.
const ID: &str = r#"<FIELD NAME="id" TYPE="int" LENGTH="10" NOTNULL="true" SEQUENCE="true"/>"#;

/// The key every table has.
const PRIMARY: &str = r#"<KEY NAME="primary" TYPE="primary" FIELDS="id"/>"#;

/// The column a field becomes in a plugin with no code.
fn column(field: &str) -> Column {
    used(field, "")
}

/// The column a field becomes in a plugin with a function that does something with a row.
fn used(field: &str, body: &str) -> Column {
    let xml = tables(&[(
        "local_sample_thing",
        &format!("<FIELDS>{ID}{field}</FIELDS><KEYS>{PRIMARY}</KEYS>"),
    )]);
    let code = format!("<?php\nfunction local_sample_use($row) {{ {body} }}\n");
    model(&[("db/install.xml", &xml), ("lib.php", &code)]).tables[0].columns[1].clone()
}

#[test]
fn a_number_is_what_its_name_and_its_length_say() {
    let instant = column(r#"<FIELD NAME="timeend" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>"#);
    assert_eq!(
        (instant.name.as_str(), instant.kind),
        ("ends_at", ColumnKind::Timestamp)
    );
    assert!(instant.nullable && instant.default.is_none());
    let made = column(r#"<FIELD NAME="timecreated" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>"#);
    assert_eq!((made.nullable, made.default), (false, Some(ColumnDefault::Now)));
    let count = column(r#"<FIELD NAME="total" TYPE="int" LENGTH="4" NOTNULL="true" DEFAULT="3"/>"#);
    assert_eq!(
        (count.kind, count.default),
        (ColumnKind::Integer { big: false }, Some(ColumnDefault::Int(3)))
    );
    let limit = column(r#"<FIELD NAME="timelimit" TYPE="int" LENGTH="10" NOTNULL="true" DEFAULT="0"/>"#);
    assert_eq!(limit.kind, ColumnKind::Integer { big: true });
    let price = column(r#"<FIELD NAME="price" TYPE="number" LENGTH="12" DECIMALS="3" NOTNULL="false"/>"#);
    assert_eq!(
        price.kind,
        ColumnKind::Decimal {
            precision: 12,
            scale: 3
        }
    );
}

#[test]
fn a_column_of_one_digit_says_yes_or_no_when_the_code_uses_it_so() {
    let visible = r#"<FIELD NAME="visible" TYPE="int" LENGTH="1" NOTNULL="true" DEFAULT="1"/>"#;
    let flag = (ColumnKind::Boolean, Some(ColumnDefault::Bool(true)));
    for body in [
        "if ($row->visible) { echo 'x'; }",
        "return $row->visible == 0;",
        "$row->visible = true;",
        "$row['visible'] = 1;",
    ] {
        let column = used(visible, body);
        assert_eq!((column.kind, column.default), flag, "{body}");
    }
    let number = (ColumnKind::Integer { big: false }, Some(ColumnDefault::Int(1)));
    for body in [
        "",
        "return $row->visible;",
        "if ($row->visible) { return $row->visible == 2; }",
        "if ($row->visible) { return $row->visible + 1; }",
        "if ($row->visible) { return $row->visible == SOME_MODE; }",
        "if ($row->visible) { switch ($row->visible) { case 3: return 1; } }",
    ] {
        let column = used(visible, body);
        assert_eq!((column.kind, column.default), number, "{body}");
    }
    let two = r#"<FIELD NAME="visible" TYPE="int" LENGTH="1" NOTNULL="true" DEFAULT="2"/>"#;
    assert_eq!(
        used(two, "if ($row->visible) { echo 'x'; }").kind,
        ColumnKind::Integer { big: false }
    );
}

#[test]
fn a_name_the_database_keeps_for_itself_is_another() {
    assert_eq!(
        column(r#"<FIELD NAME="order" TYPE="int" LENGTH="4" NOTNULL="true"/>"#).name,
        "position"
    );
    assert_eq!(
        column(r#"<FIELD NAME="group" TYPE="char" LENGTH="9" NOTNULL="true"/>"#).name,
        "group_value"
    );
}

#[test]
fn what_names_a_row_has_a_foreign_key_and_says_what_would_break_it() {
    let xml = tables(&[
        (
            "local_sample_child",
            &format!(
                "<FIELDS>{ID}\
                 <FIELD NAME=\"parentid\" TYPE=\"int\" LENGTH=\"10\" NOTNULL=\"true\"/>\
                 <FIELD NAME=\"userid\" TYPE=\"int\" LENGTH=\"10\" NOTNULL=\"true\" DEFAULT=\"0\"/>\
                 <FIELD NAME=\"otherid\" TYPE=\"int\" LENGTH=\"10\" NOTNULL=\"true\"/>\
                 <FIELD NAME=\"boardid\" TYPE=\"int\" LENGTH=\"10\" NOTNULL=\"true\"/>\
                 </FIELDS><KEYS>{PRIMARY}\
                 <KEY NAME=\"p\" TYPE=\"foreign\" FIELDS=\"parentid\" REFTABLE=\"local_sample_parent\" REFFIELDS=\"id\"/>\
                 <KEY NAME=\"b\" TYPE=\"foreign\" FIELDS=\"boardid\" REFTABLE=\"board\" REFFIELDS=\"id\"/></KEYS>"
            ),
        ),
        (
            "local_sample_parent",
            &format!("<FIELDS>{ID}</FIELDS><KEYS>{PRIMARY}</KEYS>"),
        ),
    ]);
    let model = model(&[("db/install.xml", &xml)]);
    let names: Vec<&str> = model.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        ["parent", "child"],
        "a table goes after those it refers to"
    );
    let child = &model.tables[1];
    let parent = child.column("parent_id").unwrap().reference.clone().unwrap();
    assert_eq!(
        (parent.module, parent.table.as_str(), parent.cascade),
        (None, "parent", true)
    );
    let account = child.column("account_id").unwrap();
    let person = account.reference.clone().unwrap();
    assert_eq!(
        (person.module, person.table.as_str(), person.cascade),
        (Some("identity"), "account", false)
    );
    assert!(account.nullable);
    assert!(child.column("other_ref").unwrap().reference.is_none());
    assert!(child.column("board_ref").unwrap().reference.is_none());
    assert_eq!(child.indexes, [["parent_id"], ["account_id"]]);
    assert!(says(
        &model,
        NoteState::Check,
        "where r.id is null and t.userid <> 0"
    ));
    assert!(says(&model, NoteState::Do, "local_sample_child.otherid"));
    assert!(says(&model, NoteState::Do, "local_sample_child.boardid: board"));
}

#[test]
fn tables_that_refer_to_each_other_get_the_foreign_key_of_the_first_after_both() {
    let table = |other: &str| {
        format!(
            "<FIELDS>{ID}<FIELD NAME=\"otherid\" TYPE=\"int\" LENGTH=\"10\" NOTNULL=\"false\"/></FIELDS><KEYS>{PRIMARY}\
             <KEY NAME=\"o\" TYPE=\"foreign\" FIELDS=\"otherid\" REFTABLE=\"local_sample_{other}\" REFFIELDS=\"id\"/></KEYS>"
        )
    };
    let xml = tables(&[
        ("local_sample_one", &table("two")),
        ("local_sample_two", &table("one")),
    ]);
    let model = model(&[("db/install.xml", &xml)]);
    let written = write::write(&model, &write::Options::default()).unwrap();
    let steps = written.plugin.get("src/db/steps.rs").unwrap();
    let both = steps.find("Change::CreateTable(TWO)").unwrap();
    let after = steps.find("Change::AddForeignKey").unwrap();
    assert!(both < after, "{steps}");
    assert_eq!(steps.matches("Change::AddForeignKey").count(), 1, "{steps}");
}

#[test]
fn a_unique_index_is_a_natural_key_and_a_format_is_left_out() {
    let xml = tables(&[(
        "local_sample_note",
        &format!(
            "<FIELDS>{ID}\
             <FIELD NAME=\"code\" TYPE=\"char\" LENGTH=\"20\" NOTNULL=\"false\"/>\
             <FIELD NAME=\"body\" TYPE=\"text\" NOTNULL=\"false\"/>\
             <FIELD NAME=\"bodyformat\" TYPE=\"int\" LENGTH=\"4\" NOTNULL=\"true\" DEFAULT=\"0\"/></FIELDS>\
             <KEYS>{PRIMARY}</KEYS><INDEXES><INDEX NAME=\"code\" UNIQUE=\"true\" FIELDS=\"code\"/></INDEXES>"
        ),
    )]);
    let model = model(&[("db/install.xml", &xml)]);
    let note = &model.tables[0];
    assert_eq!(note.unique, [["code"]]);
    assert_eq!(note.dropped, ["bodyformat"]);
    assert_eq!(note.column("body").unwrap().kind, ColumnKind::Text { rich: true });
    assert!(says(
        &model,
        NoteState::Check,
        "Two rows of note may share code when code is empty"
    ));
}
