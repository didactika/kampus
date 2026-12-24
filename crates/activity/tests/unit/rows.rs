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
// @package   kampus-activity
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the rows of a course module are in another one.

use kampus_activity::Identities;
use kampus_activity::rows::{Holds, KeptColumn, KeptRows, KeptTable, Origin, Place, Rows, renew};
use serde_json::{Value, json};
use uuid::Uuid;

/// The tables of a plugin: boards with cards, some under another, and what each person thinks of one.
const KEPT: KeptRows = KeptRows {
    plugin: "activity_board",
    tables: &[
        KeptTable {
            name: "board",
            by: "module_id",
            people: false,
            columns: &[
                KeptColumn::of("module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("course_id", Holds::Course),
                KeptColumn::of("written_by", Holds::Author),
                KeptColumn::of("role_id", Holds::Campus).optional(),
            ],
        },
        KeptTable {
            name: "card",
            by: "board_id",
            people: false,
            columns: &[
                KeptColumn::of("board_id", Holds::Row("board")),
                KeptColumn::of("parent_id", Holds::Row("card")).optional(),
                KeptColumn::of("group_id", Holds::Known(Identities::GROUP)).optional(),
                KeptColumn::value("text"),
            ],
        },
        KeptTable {
            name: "opinion",
            by: "card_id",
            people: true,
            columns: &[
                KeptColumn::of("card_id", Holds::Row("card")),
                KeptColumn::of("account_id", Holds::Known(Identities::ACCOUNT)),
            ],
        },
        KeptTable {
            name: "reply",
            by: "opinion_id",
            people: true,
            columns: &[KeptColumn::of("opinion_id", Holds::Row("opinion"))],
        },
    ],
    instance: None,
};

/// An identifier that is easy to read in a failure.
fn id(number: u128) -> Uuid {
    Uuid::from_u128(number)
}

/// A board with two cards, the second under the first, each with an opinion and a reply to it.
fn board() -> Rows {
    let rows = json!({
        "board": [{ "id": id(1), "module_id": id(10), "course_id": id(20), "written_by": id(30), "role_id": id(40) }],
        "card": [
            { "id": id(3), "board_id": id(1), "parent_id": id(4), "group_id": null, "text": "Below" },
            { "id": id(4), "board_id": id(1), "parent_id": null, "group_id": id(50), "text": "Above" },
        ],
        "opinion": [
            { "id": id(5), "card_id": id(3), "account_id": id(30) },
            { "id": id(6), "card_id": id(4), "account_id": id(31) },
        ],
        "reply": [{ "id": id(7), "opinion_id": id(5) }, { "id": id(8), "opinion_id": id(6) }],
    });
    serde_json::from_value(rows).unwrap()
}

/// The identifier a column of a row has.
fn of(rows: &Rows, table: &str, at: usize, column: &str) -> Option<Uuid> {
    rows[table][at][column].as_str().map(|text| text.parse().unwrap())
}

#[test]
fn a_copy_in_the_same_course_names_what_the_first_one_named() {
    let mut place = Place {
        module: id(11),
        course: id(20),
        actor: Some(id(32)),
        from: Origin::Here(id(10), id(20)),
    };
    let rows = renew(&KEPT, board(), &mut place);
    assert_ne!(of(&rows, "board", 0, "id"), Some(id(1)));
    assert_eq!(of(&rows, "board", 0, "module_id"), Some(id(11)));
    assert_eq!(of(&rows, "board", 0, "written_by"), Some(id(30)));
    assert_eq!(of(&rows, "board", 0, "role_id"), Some(id(40)));
    assert_eq!(of(&rows, "card", 0, "board_id"), of(&rows, "board", 0, "id"));
    assert_eq!(of(&rows, "card", 0, "parent_id"), of(&rows, "card", 1, "id"));
    assert_eq!(rows["card"][1]["parent_id"], Value::Null);
    assert_eq!(of(&rows, "card", 1, "group_id"), Some(id(50)));
    assert_eq!(rows["card"][0]["text"], "Below");
}

#[test]
fn a_copy_in_another_course_forgets_the_groups_of_the_first_one() {
    let mut place = Place {
        module: id(11),
        course: id(21),
        actor: None,
        from: Origin::Here(id(10), id(20)),
    };
    let rows = renew(&KEPT, board(), &mut place);
    assert_eq!(of(&rows, "board", 0, "course_id"), Some(id(21)));
    assert_eq!(rows["card"][1]["group_id"], Value::Null);
}

#[test]
fn what_comes_from_an_export_is_who_and_what_it_is_here_and_without_them_it_is_left_out() {
    let mut identities = Identities::default();
    identities.insert(Identities::ACCOUNT, id(31), id(131));
    let mut place = Place {
        module: id(11),
        course: id(21),
        actor: Some(id(32)),
        from: Origin::Export(&mut identities),
    };
    let rows = renew(&KEPT, board(), &mut place);
    assert_eq!(
        of(&rows, "board", 0, "written_by"),
        Some(id(32)),
        "whoever brings it answers for it"
    );
    assert_eq!(
        rows["board"][0]["role_id"],
        Value::Null,
        "a role is of its campus"
    );
    assert_eq!(rows["opinion"].len(), 1, "somebody did not come");
    assert_eq!(of(&rows, "opinion", 0, "account_id"), Some(id(131)));
    assert_eq!(rows["reply"].len(), 1, "nor did what hung from what they did");
    assert_eq!(of(&rows, "reply", 0, "opinion_id"), of(&rows, "opinion", 0, "id"));
}

#[test]
fn what_no_table_keeps_and_what_has_no_identifier_are_not_brought() {
    let mut rows = board();
    rows.insert("elsewhere".to_owned(), Vec::new());
    rows.get_mut("card").unwrap()[0].remove("id");
    let mut place = Place {
        module: id(11),
        course: id(20),
        actor: None,
        from: Origin::Here(id(10), id(20)),
    };
    let rows = renew(&KEPT, rows, &mut place);
    assert!(!rows.contains_key("elsewhere"));
    assert_eq!(rows["card"].len(), 1);
    assert_eq!(rows["opinion"].len(), 1, "it had nothing to be about");
}

#[test]
fn a_file_is_the_one_that_came_and_what_had_one_that_did_not_come_is_left_out() {
    const SHELF: KeptRows = KeptRows {
        plugin: "activity_shelf",
        tables: &[KeptTable {
            name: "book",
            by: "module_id",
            people: false,
            columns: &[
                KeptColumn::of("module_id", Holds::Known(Identities::MODULE)),
                KeptColumn::of("file_id", Holds::File("activity_shelf.books")),
                KeptColumn::of("cover_id", Holds::File("activity_shelf.covers")).optional(),
            ],
        }],
        instance: None,
    };
    let rows = json!({ "book": [
        { "id": id(1), "module_id": id(10), "file_id": id(60), "cover_id": id(61) },
        { "id": id(2), "module_id": id(10), "file_id": id(62), "cover_id": null },
        { "id": id(3), "module_id": id(10), "file_id": null, "cover_id": null },
    ] });
    let mut identities = Identities::default();
    identities.insert(Identities::FILE, id(60), id(160));
    let mut place = Place {
        module: id(11),
        course: id(21),
        actor: None,
        from: Origin::Export(&mut identities),
    };
    let rows = renew(&SHELF, serde_json::from_value(rows).unwrap(), &mut place);
    assert_eq!(rows["book"].len(), 2);
    assert_eq!(of(&rows, "book", 0, "file_id"), Some(id(160)));
    assert_eq!(rows["book"][0]["cover_id"], Value::Null);
    assert_eq!(
        rows["book"][1]["file_id"],
        Value::Null,
        "one that never had a file stays"
    );
}

#[test]
fn what_people_did_names_the_rows_of_a_part_that_was_brought_before() {
    let mut identities = Identities::default();
    identities.insert(Identities::ACCOUNT, id(30), id(30));
    let mut prepared = board();
    let opinions = prepared.remove("opinion").unwrap();
    prepared.remove("reply");
    let mut bring = |rows: Rows| {
        let mut place = Place {
            module: id(11),
            course: id(21),
            actor: None,
            from: Origin::Export(&mut identities),
        };
        renew(&KEPT, rows, &mut place)
    };
    prepared.get_mut("board").unwrap()[0].insert("written_by".to_owned(), json!(id(30)));
    let prepared = bring(prepared);
    let brought = bring(Rows::from([("opinion".to_owned(), opinions)]));
    assert_eq!(brought["opinion"].len(), 1, "somebody did not come");
    assert_eq!(
        of(&brought, "opinion", 0, "card_id"),
        of(&prepared, "card", 0, "id")
    );
}
