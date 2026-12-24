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

//! Replaying the steps of a plugin: what each one adds must make sense after the ones before it.

use std::collections::BTreeSet;

use kampus_common::FieldError;

use super::{ColumnSpec, ColumnType, MAX_TEXT, Migration, Schema, TableSpec};
use crate::manifest::is_name;

/// How many tables a plugin may have.
const TABLES: usize = 40;

/// How many columns a table may have.
const COLUMNS: usize = 60;

/// How many keys and indexes a table may have.
const INDEXES: usize = 12;

/// How many steps a plugin may have.
const STEPS: usize = 500;

/// The tables the steps leave, or everything wrong with them.
pub(super) fn replay(migrations: &[Migration]) -> Result<Schema, Vec<FieldError>> {
    let mut schema = Schema::default();
    let mut problems = Vec::new();
    let mut expect = |holds: bool, field: String, rule: &str| {
        if !holds {
            problems.push(FieldError::new(field, rule));
        }
    };
    expect(migrations.len() <= STEPS, "migrations".to_owned(), "length");
    for (at, step) in migrations.iter().enumerate() {
        let place = format!("migrations[{at}]");
        let named =
            !step.name.trim().is_empty() && step.name.len() <= 100 && !step.name.contains(char::is_control);
        expect(named, format!("{place}.name"), "text");
        for table in &step.tables {
            let place = format!("{place}.{}", table.name);
            expect(
                is_name(&table.name) && table.name.len() <= 40,
                place.clone(),
                "name",
            );
            expect(!schema.tables.contains_key(&table.name), place.clone(), "unique");
            for (part, rule) in table_problems(table, &schema) {
                expect(false, format!("{place}.{part}"), rule);
            }
            schema.tables.insert(table.name.clone(), table.clone());
        }
        for added in &step.columns {
            let place = format!("{place}.{}.{}", added.table, added.column.name);
            let problem = column_problem(&added.column, &schema);
            expect(problem.is_none(), place.clone(), problem.unwrap_or_default());
            let filled = added.column.optional || added.column.default.is_some();
            expect(filled, place.clone(), "optional_or_default");
            match schema.tables.get_mut(&added.table) {
                Some(table) => {
                    let new = table.columns.iter().all(|c| c.name != added.column.name);
                    expect(new && table.columns.len() < COLUMNS, place, "unique");
                    table.columns.push(added.column.clone());
                }
                None => expect(false, place, "table"),
            }
        }
        for added in &step.indexes {
            let place = format!("{place}.{}.indexes", added.table);
            match schema.tables.get_mut(&added.table) {
                Some(table) => {
                    expect(holds_columns(table, &added.columns), place.clone(), "column");
                    let new = !table.indexes.contains(&added.columns);
                    expect(new && table.indexes.len() < INDEXES, place, "unique");
                    table.indexes.push(added.columns.clone());
                }
                None => expect(false, place, "table"),
            }
        }
    }
    expect(schema.tables.len() <= TABLES, "migrations".to_owned(), "length");
    if problems.is_empty() {
        Ok(schema)
    } else {
        Err(problems)
    }
}

/// What is wrong with a table, by the part of it.
fn table_problems(table: &TableSpec, schema: &Schema) -> Vec<(String, &'static str)> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    if table.columns.is_empty() || table.columns.len() > COLUMNS {
        problems.push(("columns".to_owned(), "length"));
    }
    for column in &table.columns {
        if !seen.insert(column.name.as_str()) {
            problems.push((column.name.clone(), "unique"));
        }
        if let Some(problem) = column_problem(column, schema) {
            problems.push((column.name.clone(), problem));
        }
    }
    let required = |name: &String| table.columns.iter().any(|c| c.name == *name && !c.optional);
    if !holds_columns(table, &table.key) || !table.key.iter().all(required) {
        problems.push(("key".to_owned(), "column"));
    }
    if table.unique.len() + table.indexes.len() > INDEXES {
        problems.push(("indexes".to_owned(), "length"));
    }
    if !table
        .unique
        .iter()
        .chain(&table.indexes)
        .all(|c| holds_columns(table, c))
    {
        problems.push(("indexes".to_owned(), "column"));
    }
    problems
}

/// Whether some columns are of a table, none twice, and may be kept in an index: neither documents nor long texts.
fn holds_columns(table: &TableSpec, columns: &[String]) -> bool {
    let distinct: BTreeSet<&String> = columns.iter().collect();
    let indexed = |name: &String| {
        table.columns.iter().any(|c| {
            c.name == *name
                && c.kind != ColumnType::Json
                && (c.kind != ColumnType::Text || c.longest() <= 500)
        })
    };
    (1..=5).contains(&columns.len()) && distinct.len() == columns.len() && columns.iter().all(indexed)
}

/// What is wrong with a column on its own.
fn column_problem(column: &ColumnSpec, schema: &Schema) -> Option<&'static str> {
    let text = column.kind == ColumnType::Text;
    if !is_name(&column.name) || column.name.len() > 40 {
        return Some("name");
    }
    if !text && (column.max.is_some() || !column.options.is_empty()) {
        return Some("type");
    }
    if column.max.is_some_and(|m| m == 0 || m > MAX_TEXT) {
        return Some("range");
    }
    let fits = |t: &String| fits(t, column);
    if column.options.len() > 100 || !column.options.iter().all(fits) {
        return Some("options");
    }
    if let Some(table) = &column.references {
        let target = schema.tables.get(table);
        let single = target.is_some_and(|t| {
            t.key.len() == 1
                && t.columns
                    .iter()
                    .any(|c| c.name == t.key[0] && c.kind == column.kind)
        });
        if column.kind != ColumnType::Uuid || !single {
            return Some("reference");
        }
    }
    let default = match (&column.default, column.kind) {
        (None, _) | (Some(serde_json::Value::Bool(_)), ColumnType::Boolean) => true,
        (Some(serde_json::Value::Number(n)), ColumnType::Integer) => n.as_i64().is_some(),
        (Some(serde_json::Value::String(value)), ColumnType::Text) => {
            fits(value) && (column.options.is_empty() || column.options.contains(value))
        }
        _ => false,
    };
    (!default).then_some("default")
}

/// Whether a column takes a text: it is short enough, and holds neither a null character, which the database does not
/// keep, nor a place the database layer fills in what it writes.
fn fits(text: &str, column: &ColumnSpec) -> bool {
    text.chars().count() <= usize::from(column.longest()) && !text.contains('\0') && !text.contains("{schema")
}
