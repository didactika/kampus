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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin asks of its tables, checked before it is asked of the database.

use kampus_common::Result;
use kampus_plugin_host::Manifest;
use kampus_plugin_host::storage::memory::Tables;
use kampus_plugin_host::storage::{Cell, Change, Write, changes, job, selection};
use kampus_plugin_host::wit::storage as wit;
use uuid::Uuid;
use wit::{Comparison, Value};

/// A plugin with a table.
const PLUGIN: &str = r#"
[plugin]
id = "org.example.notes"
type = "local"
name = "notes"
version = "1.0.0"
publisher = "org.example"
sdk = "^1.0"
license = "MIT"
summary = "Notes."

[capabilities]
storage = "Keeps notes."
events = "Tells of each note."
jobs = "Sorts the notes."

[[events]]
name = "note_written"
summary = "A note was written."
fields = ["note"]

[[jobs]]
name = "sort"
summary = "Sorts the notes."

[[migrations]]
name = "notes"
[[migrations.tables]]
name = "note"
key = ["id"]
columns = [
    { name = "id", type = "uuid" },
    { name = "text", type = "text", max = 10 },
    { name = "mark", type = "text", options = ["a", "b"], default = "a" },
    { name = "weight", type = "decimal", optional = true },
    { name = "at", type = "timestamp", optional = true },
    { name = "more", type = "json", optional = true },
]
"#;

/// A value of a column.
fn cell(column: &str, value: Value) -> wit::Cell {
    wit::Cell {
        column: column.to_owned(),
        value,
    }
}

/// A text.
fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

/// The rule that a change breaks, with its field.
fn broken(change: &wit::Change) -> (String, String) {
    let manifest = Manifest::parse(PLUGIN).unwrap();
    let schema = manifest.schema();
    let error = changes(&manifest, &schema, std::slice::from_ref(change))
        .map(|_| ())
        .unwrap_err();
    error.fields().first().map_or_else(
        || (error.code().to_owned(), String::new()),
        |f| (f.field.clone(), f.rule.clone()),
    )
}

/// The note of a test, with one value that is another.
fn note(column: &str, value: Value) -> wit::Change {
    let mut values = vec![
        cell("id", text("01890a5d-ac96-774b-bcce-b302099a8057")),
        cell("text", text("one")),
    ];
    values.retain(|c| c.column != column);
    values.push(cell(column, value));
    wit::Change::Insert(wit::NewRow {
        table: "note".to_owned(),
        values,
    })
}

#[test]
fn a_value_that_does_not_fit_its_column_is_refused() {
    let long = "x".repeat(11);
    let heavy = format!("\"{}\"", "x".repeat(70_000));
    for (column, value, rule) in [
        ("id", text("1"), "uuid"),
        ("id", Value::Integer(1), "type"),
        ("text", Value::Null, "required"),
        ("text", text(&long), "length"),
        ("text", text("a\0b"), "text"),
        ("mark", text("c"), "one_of"),
        ("weight", text("1.23456"), "decimal"),
        ("weight", text("1e400"), "decimal"),
        ("weight", text("999999999999999"), "decimal"),
        ("at", text("yesterday"), "instant"),
        ("more", Value::Json("{".to_owned()), "json"),
        ("more", Value::Json(r#"{"a":"\u0000"}"#.to_owned()), "text"),
        ("more", Value::Json(heavy), "length"),
        ("other", text("x"), "column"),
    ] {
        let found = broken(&note(column, value.clone()));
        assert_eq!(found.1, rule, "{column} {value:?}: {found:?}");
    }
}

#[test]
fn a_change_of_every_row_or_of_a_key_is_refused() {
    let table = || "note".to_owned();
    let is_it = || {
        vec![wit::Condition {
            column: "id".to_owned(),
            comparison: Comparison::Eq,
            values: vec![text("01890a5d-ac96-774b-bcce-b302099a8057")],
        }]
    };
    let update = |where_: Vec<wit::Condition>, column: &str, value: &str| {
        wit::Change::Update(wit::ChangedRows {
            table: table(),
            where_,
            values: vec![cell(column, text(value))],
        })
    };
    assert_eq!(broken(&update(Vec::new(), "text", "x")).0, "where");
    assert_eq!(
        broken(&update(is_it(), "id", "01890a5d-ac96-774b-bcce-b302099a8057")).1,
        "key"
    );
    assert_eq!(
        broken(&wit::Change::Delete(wit::RemovedRows {
            table: table(),
            where_: Vec::new()
        }))
        .0,
        "where"
    );
    assert_eq!(
        broken(&wit::Change::Insert(wit::NewRow {
            table: "account".to_owned(),
            values: Vec::new()
        }))
        .0,
        "storage.table_unknown"
    );
}

#[test]
fn a_condition_compares_what_can_be_compared() {
    let manifest = Manifest::parse(PLUGIN).unwrap();
    let schema = manifest.schema();
    let ask = |column: &str, comparison, values: Vec<Value>| -> Result<()> {
        let asked = wit::Selection {
            table: "note".to_owned(),
            columns: Vec::new(),
            where_: vec![wit::Condition {
                column: column.to_owned(),
                comparison,
                values,
            }],
            order: Vec::new(),
            limit: 10,
            offset: 0,
        };
        selection(&schema, &asked).map(drop)
    };
    assert!(ask("weight", Comparison::Lt, vec![Value::Integer(3)]).is_ok());
    assert!(ask("more", Comparison::Ne, vec![Value::Null]).is_ok());
    for (column, comparison, values) in [
        ("more", Comparison::Eq, vec![Value::Json("{}".to_owned())]),
        ("weight", Comparison::Lt, vec![Value::Null]),
        ("weight", Comparison::Has, vec![Value::Integer(3)]),
        ("text", Comparison::Eq, vec![]),
        ("text", Comparison::Eq, vec![text("a"), text("b")]),
        ("text", Comparison::OneOf, vec![Value::Null]),
        ("text", Comparison::OneOf, vec![text("a"); 501]),
    ] {
        assert_eq!(
            ask(column, comparison, values).unwrap_err().code(),
            "storage.invalid",
            "{column} {comparison:?}"
        );
    }
}

#[test]
fn a_read_is_bounded_and_always_in_the_same_order() {
    let manifest = Manifest::parse(PLUGIN).unwrap();
    let schema = manifest.schema();
    let read = |limit, offset, order: &str| wit::Selection {
        table: "note".to_owned(),
        columns: vec!["text".to_owned()],
        where_: Vec::new(),
        order: vec![wit::Order {
            column: order.to_owned(),
            descending: true,
        }],
        limit,
        offset,
    };
    let query = selection(&schema, &read(10, 0, "text")).unwrap();
    let order: Vec<&str> = query.order.iter().map(|(c, _)| c.name.as_str()).collect();
    assert_eq!(order, ["text", "id"]);
    for asked in [
        read(0, 0, "text"),
        read(501, 0, "text"),
        read(1, 100_001, "text"),
        read(1, 0, "more"),
    ] {
        assert!(selection(&schema, &asked).is_err(), "{asked:?}");
    }
}

#[test]
fn only_what_is_declared_is_told_or_left_for_later() {
    let event = |name: &str, payload: &str| {
        wit::Change::Publish(wit::Event {
            name: name.to_owned(),
            object: None,
            payload: payload.to_owned(),
        })
    };
    assert_eq!(broken(&event("courses.course_created", "{}")).0, "events.unknown");
    assert_eq!(
        broken(&event("note_written", r#"{"who":1}"#)),
        ("payload.who".to_owned(), "one_of".to_owned())
    );
    assert_eq!(broken(&event("note_written", "[]")).1, "object");
    let manifest = Manifest::parse(PLUGIN).unwrap();
    let later = |name: &str, delay| wit::Job {
        name: name.to_owned(),
        payload: "{}".to_owned(),
        delay,
    };
    assert!(job(&manifest, &later("sort", 60)).is_ok());
    assert_eq!(
        job(&manifest, &later("other", 0)).unwrap_err().code(),
        "jobs.unknown"
    );
    assert_eq!(
        job(&manifest, &later("sort", 40 * 86_400)).unwrap_err().fields()[0].field,
        "delay"
    );
}

#[test]
fn an_instant_is_kept_as_the_database_keeps_it() {
    let manifest = Manifest::parse(PLUGIN).unwrap();
    let schema = manifest.schema();
    let asked = [note("at", text("2027-01-01T01:00:00.123456789+01:00"))];
    let checked = changes(&manifest, &schema, &asked).unwrap();
    let Change::Write(Write::Insert(_, values)) = &checked[0] else {
        panic!("a row is added")
    };
    let at = values
        .iter()
        .find(|(c, _)| c.name == "at")
        .map(|(_, v)| v.clone())
        .unwrap();
    assert!(matches!(at, Cell::Timestamp(_)));
    assert_eq!(at.to_wit(), text("2027-01-01T00:00:00.123456Z"));
}

#[test]
fn the_memory_forgets_a_person_as_the_campus_does() {
    let text = PLUGIN.replace(
        r#"{ name = "id", type = "uuid" },"#,
        r#"{ name = "id", type = "uuid" },
    { name = "author", type = "account" },
    { name = "reader", type = "account", optional = true },"#,
    );
    let manifest = Manifest::parse(&text).unwrap();
    let schema = manifest.schema();
    let (ana, luis) = (Uuid::now_v7(), Uuid::now_v7());
    let noted = |author: Uuid, reader: Uuid| {
        wit::Change::Insert(wit::NewRow {
            table: "note".to_owned(),
            values: vec![
                cell("id", self::text(&Uuid::now_v7().to_string())),
                cell("author", self::text(&author.to_string())),
                cell("reader", self::text(&reader.to_string())),
                cell("text", self::text("one")),
            ],
        })
    };
    let asked = [noted(ana, luis), noted(luis, ana)];
    let checked = changes(&manifest, &schema, &asked).unwrap();
    let writes: Vec<&Write<'_>> = checked
        .iter()
        .filter_map(|change| match change {
            Change::Write(write) => Some(write),
            _ => None,
        })
        .collect();
    let mut tables = Tables::new(manifest.schema());
    tables.write(&writes).unwrap();
    tables.forget(ana);
    let left = tables.rows("note");
    assert_eq!(left.len(), 1, "what is of nobody else goes");
    assert_eq!(left[0]["author"], Cell::Uuid(luis));
    assert_eq!(
        left[0]["reader"],
        Cell::Null,
        "what may be without a person stays without"
    );
}
