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

//! The tables of a plugin: the database and the memory of the tests answer the same to everything a plugin asks.

use kampus_common::Result;
use kampus_db::{Database, ModuleSteps, Prefix, Upgrader};
use kampus_plugin_host::Manifest;
use kampus_plugin_host::schema::{Schema, steps};
use kampus_plugin_host::storage::memory::Tables;
use kampus_plugin_host::storage::{Change, Row, Write, changes, count, postgres, selection};
use kampus_plugin_host::wit::storage as wit;
use uuid::Uuid;
use wit::{Comparison, Value};

use crate::prepared::local_manifest;

/// Topics with notes, with a column of each type.
const TABLES: &str = r#"
    capabilities.storage = "Keeps notes."

    [[migrations]]
    name = "topics and notes"
    [[migrations.tables]]
    name = "topic"
    columns = [{ name = "id", type = "uuid" }, { name = "name", type = "text", max = 40 }]
    key = ["id"]
    unique = [["name"]]
    [[migrations.tables]]
    name = "note"
    columns = [
        { name = "topic", type = "uuid", references = "topic" },
        { name = "order", type = "integer" },
        { name = "text", type = "text", max = 200, optional = true },
        { name = "state", type = "text", options = ["draft", "ready"], default = "draft" },
        { name = "weight", type = "decimal", optional = true },
        { name = "pinned", type = "boolean", default = false },
        { name = "day", type = "date", optional = true },
        { name = "at", type = "timestamp", optional = true },
        { name = "more", type = "json", optional = true },
    ]
    key = ["topic", "order"]
    indexes = [["state", "day"]]

    [[migrations]]
    name = "an author"
    columns = [{ table = "note", column = { name = "stars", type = "integer", default = 0 } }]
    indexes = [{ table = "note", columns = ["stars"] }]
"#;

/// The tables in the two places, asked for the same.
struct Both {
    /// The declaration.
    manifest: Manifest,
    /// The tables it leaves.
    schema: Schema,
    /// The database.
    db: Database,
    /// The schema of the database they are in.
    place: String,
    /// The memory.
    memory: Tables,
}

impl Both {
    /// The tables of the declaration, in a schema of their own.
    async fn new() -> Self {
        let manifest = local_manifest(TABLES);
        let url = std::env::var("KAMPUS_TEST_DATABASE_URL").expect("KAMPUS_TEST_DATABASE_URL is set");
        let prefix: Prefix = format!("t{}_", &Uuid::now_v7().simple().to_string()[26..])
            .parse()
            .expect("a prefix");
        let db = Database::connect(&url, prefix, 2)
            .await
            .expect("the database answers");
        let steps = Box::leak(steps(&manifest.migrations).into_boxed_slice());
        let module = [ModuleSteps {
            module: "local_sample",
            steps,
        }];
        Upgrader::new(&db, &module, "1.0.0")
            .apply(true)
            .await
            .expect("the tables are made");
        let schema = manifest.schema();
        let place = db.prefix().schema("local_sample");
        Self {
            memory: Tables::new(schema.clone()),
            manifest,
            schema,
            db,
            place,
        }
    }

    /// Makes some changes in both places, which touch the same rows or fail the same way.
    async fn apply(&mut self, asked: &[wit::Change]) -> Result<Vec<u64>> {
        let checked = changes(&self.manifest, &self.schema, asked)?;
        let writes: Vec<&Write<'_>> = checked
            .iter()
            .map(|change| {
                if let Change::Write(write) = change {
                    write
                } else {
                    panic!("only writes")
                }
            })
            .collect();
        let mut tx = self.db.begin().await?;
        let kept = postgres::write(&mut tx, &self.place, &writes).await;
        if kept.is_ok() {
            tx.commit().await.expect("it is kept");
        }
        let memory = self.memory.write(&writes);
        match (kept, memory) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a, b, "{asked:?}");
                Ok(a)
            }
            (Err(a), Err(b)) => {
                assert_eq!(a.code(), b.code(), "{asked:?}");
                Err(a)
            }
            (a, b) => panic!("{a:?} and {b:?} for {asked:?}"),
        }
    }

    /// Reads in both places, which answer the same.
    async fn select(&self, asked: &wit::Selection) -> Vec<Row> {
        let query = selection(&self.schema, asked).expect("the read is right");
        let mut tx = self.db.begin().await.expect("the database answers");
        let found = postgres::select(&mut tx, &self.place, &query)
            .await
            .expect("it is read");
        assert_eq!(found, self.memory.select(&query).unwrap(), "{asked:?}");
        let (table, filters) = count(&self.schema, &asked.table, &asked.where_).unwrap();
        let all = postgres::count(&mut tx, &self.place, table, &filters)
            .await
            .unwrap();
        assert_eq!(all, self.memory.count(table, &filters), "{asked:?}");
        found
    }

    /// Deletes the schemas of the test.
    async fn close(self) {
        for module in ["local_sample", "core"] {
            let sql = format!(
                "drop schema if exists {} cascade",
                self.db.prefix().schema(module)
            );
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .execute(self.db.pool())
                .await
                .expect("it is deleted");
        }
    }
}

/// A text.
fn text(value: impl std::fmt::Display) -> Value {
    Value::Text(value.to_string())
}

/// A row.
fn row(cells: &[(&str, Value)]) -> Vec<wit::Cell> {
    cells
        .iter()
        .map(|(column, value)| wit::Cell {
            column: (*column).to_owned(),
            value: value.clone(),
        })
        .collect()
}

/// A row to add.
fn insert(table: &str, cells: &[(&str, Value)]) -> wit::Change {
    wit::Change::Insert(wit::NewRow {
        table: table.to_owned(),
        values: row(cells),
    })
}

/// A condition.
fn when(column: &str, comparison: Comparison, values: &[Value]) -> wit::Condition {
    wit::Condition {
        column: column.to_owned(),
        comparison,
        values: values.to_vec(),
    }
}

/// A read of the notes.
fn notes(conditions: Vec<wit::Condition>, order: &[(&str, bool)]) -> wit::Selection {
    wit::Selection {
        table: "note".to_owned(),
        columns: Vec::new(),
        where_: conditions,
        order: order
            .iter()
            .map(|(c, d)| wit::Order {
                column: (*c).to_owned(),
                descending: *d,
            })
            .collect(),
        limit: 100,
        offset: 0,
    }
}

/// Everything a plugin may ask a column.
fn questions(topic: Uuid) -> Vec<Vec<wit::Condition>> {
    use Comparison::{Eq, Ge, Gt, Has, Le, Lt, Ne, OneOf};
    vec![
        vec![],
        vec![when("topic", Eq, &[text(topic)])],
        vec![
            when("order", Gt, &[Value::Integer(1)]),
            when("order", Le, &[Value::Integer(4)]),
        ],
        vec![when(
            "order",
            OneOf,
            &[Value::Integer(0), Value::Integer(3), Value::Integer(9)],
        )],
        vec![when("order", OneOf, &[])],
        vec![when("text", Eq, &[Value::Null])],
        vec![when("text", Ne, &[Value::Null])],
        vec![when("text", Ne, &[text("Nota 1")])],
        vec![when("text", Has, &[text("NOTA")])],
        vec![when("text", Has, &[text("%")])],
        vec![when("text", Has, &[text("'; drop table note; --")])],
        vec![when("weight", Lt, &[text("2.5")])],
        vec![when("weight", Ge, &[Value::Integer(1)])],
        vec![when("pinned", Eq, &[Value::Boolean(true)])],
        vec![when("day", Ge, &[text("2027-01-02")])],
        vec![when("at", Lt, &[text("2027-01-01T03:00:00+01:00")])],
        vec![when("more", Eq, &[Value::Null])],
        vec![
            when("state", OneOf, &[text("ready")]),
            when("stars", Eq, &[Value::Integer(0)]),
        ],
    ]
}

#[tokio::test]
async fn the_database_and_the_memory_answer_the_same() {
    let mut both = Both::new().await;
    let topic = Uuid::now_v7();
    let mut asked = vec![insert("topic", &[("id", text(topic)), ("name", text("Tema"))])];
    for at in 0..6_i64 {
        let mut cells = vec![("topic", text(topic)), ("order", Value::Integer(at))];
        if at % 2 == 1 {
            cells.push(("text", text(format!("Nota {at} 100 %"))));
            cells.push(("weight", text(format!("{at}.25"))));
            cells.push(("more", Value::Json(format!("{{\"at\":{at}}}"))));
        }
        if at % 3 == 0 {
            cells.push(("day", text(format!("2027-01-0{}", at + 1))));
            cells.push(("at", text(format!("2027-01-01T0{at}:00:00.123456789Z"))));
            cells.push(("state", text("ready")));
            cells.push(("pinned", Value::Boolean(true)));
        }
        asked.push(insert("note", &cells));
    }
    both.apply(&asked).await.unwrap();
    for conditions in questions(topic) {
        both.select(&notes(conditions, &[])).await;
    }
    for order in [
        ("text", false),
        ("text", true),
        ("weight", true),
        ("day", false),
        ("pinned", true),
    ] {
        both.select(&notes(Vec::new(), &[order])).await;
    }
    let mut part = notes(Vec::new(), &[("order", true)]);
    (part.limit, part.offset, part.columns) = (2, 1, vec!["order".to_owned()]);
    let found = both.select(&part).await;
    assert_eq!(
        found.iter().map(|r| r[0].to_wit()).collect::<Vec<_>>(),
        [Value::Integer(4), Value::Integer(3)]
    );
    both.close().await;
}

#[tokio::test]
async fn changes_are_kept_all_or_none() {
    let mut both = Both::new().await;
    let (one, two) = (Uuid::now_v7(), Uuid::now_v7());
    let note = |topic: Uuid, at: i64| [("topic", text(topic)), ("order", Value::Integer(at))];
    both.apply(&[
        insert("topic", &[("id", text(one)), ("name", text("Uno"))]),
        insert("topic", &[("id", text(two)), ("name", text("Dos"))]),
        insert("note", &note(one, 1)),
        insert("note", &note(one, 2)),
        insert("note", &note(two, 1)),
    ])
    .await
    .unwrap();

    let twice = both
        .apply(&[insert("note", &note(two, 5)), insert("note", &note(one, 1))])
        .await;
    assert_eq!(twice.unwrap_err().code(), "db.unique_violation");
    let named = both
        .apply(&[insert(
            "topic",
            &[("id", text(Uuid::now_v7())), ("name", text("Uno"))],
        )])
        .await;
    assert_eq!(named.unwrap_err().code(), "db.unique_violation");
    let of_nothing = both.apply(&[insert("note", &note(Uuid::now_v7(), 1))]).await;
    assert_eq!(of_nothing.unwrap_err().code(), "db.foreign_key_violation");
    assert_eq!(both.select(&notes(Vec::new(), &[])).await.len(), 3);

    let put = |at: i64, words: &str| {
        let mut cells = note(one, at).to_vec();
        cells.push(("text", text(words)));
        wit::Change::Put(wit::NewRow {
            table: "note".to_owned(),
            values: row(&cells),
        })
    };
    assert_eq!(
        both.apply(&[put(1, "a"), put(1, "b"), put(7, "c")])
            .await
            .unwrap(),
        [1, 1, 1]
    );
    let kept = both
        .select(&notes(vec![when("text", Comparison::Eq, &[text("b")])], &[]))
        .await;
    assert_eq!(kept.len(), 1);

    let update = wit::Change::Update(wit::ChangedRows {
        table: "note".to_owned(),
        where_: vec![when("topic", Comparison::Eq, &[text(one)])],
        values: row(&[("state", text("ready")), ("text", Value::Null)]),
    });
    let gone = wit::Change::Delete(wit::RemovedRows {
        table: "topic".to_owned(),
        where_: vec![when("id", Comparison::Eq, &[text(one)])],
    });
    assert_eq!(both.apply(&[update, gone]).await.unwrap(), [3, 1]);
    assert_eq!(
        both.select(&notes(Vec::new(), &[])).await.len(),
        1,
        "the notes go with their topic"
    );
    both.close().await;
}
