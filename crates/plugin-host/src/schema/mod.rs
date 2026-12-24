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

//! The tables of a plugin: the steps its manifest writes, in the few types a plugin may use, and what they leave. The
//! host turns each step into one of the neutral schema of the database layer, so a plugin writes no SQL and its tables
//! keep the conventions of the campus.

pub mod intern;
mod replay;

use std::collections::BTreeMap;

use kampus_common::FieldError;
use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};
use serde::{Deserialize, Serialize};

/// The longest document a column of documents holds, in bytes.
pub const MAX_JSON: usize = 64 * 1024;

/// The longest text a column may take, in characters.
pub const MAX_TEXT: u16 = 50_000;

/// The type of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnType {
    /// An identifier.
    Uuid,
    /// A text of at most `max` characters.
    Text,
    /// A whole number.
    Integer,
    /// A number with four decimals.
    Decimal,
    /// Yes or no.
    Boolean,
    /// A day.
    Date,
    /// An instant.
    Timestamp,
    /// A document.
    Json,
    /// An account: personal data, given to its owner and deleted with them.
    Account,
    /// A course; the row goes with it.
    Course,
    /// An activity or material of a course; the row goes with it.
    CourseModule,
    /// A scope, such as a campus or a course; the row goes with it.
    Scope,
}

impl ColumnType {
    /// The table of the campus a column of the type refers to: its module and its name.
    #[must_use]
    pub const fn refers_to(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Account => Some(("identity", "account")),
            Self::Course => Some(("courses", "course")),
            Self::CourseModule => Some(("activities", "course_module")),
            Self::Scope => Some(("access", "scope")),
            _ => None,
        }
    }
}

/// A column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColumnSpec {
    /// Its name.
    pub name: String,
    /// Its type.
    #[serde(rename = "type")]
    pub kind: ColumnType,
    /// Whether a row may be without it.
    #[serde(default)]
    pub optional: bool,
    /// The longest text it takes, in characters: 255 when not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u16>,
    /// The only texts it takes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// The value of a row that gives none: a text, a whole number or yes or no, as its type is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    /// The table of the plugin whose key it holds; its rows go with the one they refer to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<String>,
}

impl ColumnSpec {
    /// The longest text it takes.
    #[must_use]
    pub fn longest(&self) -> u16 {
        self.max.unwrap_or(255)
    }
}

/// A table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableSpec {
    /// Its name.
    pub name: String,
    /// Its columns.
    pub columns: Vec<ColumnSpec>,
    /// The columns that tell one row from another.
    pub key: Vec<String>,
    /// Other columns no two rows share.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unique: Vec<Vec<String>>,
    /// The columns its rows are found or ordered by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub indexes: Vec<Vec<String>>,
}

/// A column added to a table that exists: optional, or with a default, since the table may have rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddedColumn {
    /// The table.
    pub table: String,
    /// The column.
    pub column: ColumnSpec,
}

/// An index added to a table that exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddedIndex {
    /// The table.
    pub table: String,
    /// Its columns.
    pub columns: Vec<String>,
}

/// One step of the tables of a plugin, applied whole or not at all. A step that was published never changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Migration {
    /// What it does, in a few words.
    pub name: String,
    /// The tables it adds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<TableSpec>,
    /// The columns it adds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<AddedColumn>,
    /// The indexes it adds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub indexes: Vec<AddedIndex>,
}

/// The tables some steps leave, by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Schema {
    /// The tables.
    pub tables: BTreeMap<String, TableSpec>,
}

impl Schema {
    /// The tables some steps leave.
    ///
    /// # Errors
    ///
    /// Everything wrong with the steps.
    pub fn of(migrations: &[Migration]) -> Result<Self, Vec<FieldError>> {
        replay::replay(migrations)
    }

    /// The columns that hold an account, with their tables: the personal data of the plugin.
    #[must_use]
    pub fn personal(&self) -> Vec<(&TableSpec, &ColumnSpec)> {
        self.tables
            .values()
            .flat_map(|table| table.columns.iter().map(move |column| (table, column)))
            .filter(|(_, column)| column.kind == ColumnType::Account)
            .collect()
    }
}

/// The steps of the database layer that some migrations are.
#[must_use]
pub fn steps(migrations: &[Migration]) -> Vec<Step> {
    let mut known: BTreeMap<&str, &TableSpec> = BTreeMap::new();
    let mut steps = Vec::new();
    for (sequence, migration) in (1_u32..).zip(migrations) {
        known.extend(migration.tables.iter().map(|t| (t.name.as_str(), t)));
        let mut changes: Vec<Change> = migration
            .tables
            .iter()
            .map(|table| Change::CreateTable(created(table, &known)))
            .collect();
        for added in &migration.columns {
            changes.extend(added_column(added, &known));
        }
        for added in &migration.indexes {
            changes.push(Change::AddIndex {
                table: intern::text(&added.table),
                index: index(&added.columns),
            });
        }
        steps.push(Step {
            sequence,
            name: intern::text(&migration.name),
            revert: &[],
            action: None,
            changes: intern::list(changes),
        });
    }
    steps
}

/// A table of the neutral schema.
fn created(table: &TableSpec, known: &BTreeMap<&str, &TableSpec>) -> Table {
    Table {
        name: intern::text(&table.name),
        columns: intern::list(table.columns.iter().map(column)),
        primary_key: intern::texts(&table.key),
        unique: intern::list(table.unique.iter().map(intern::texts)),
        foreign_keys: intern::list(table.columns.iter().filter_map(|c| foreign_key(c, known))),
        checks: intern::list(table.columns.iter().filter_map(check)),
        indexes: intern::list(table.indexes.iter().map(|i| index(i))),
        without_natural_key: table
            .unique
            .is_empty()
            .then_some("the plugin tells its rows apart by their key"),
    }
}

/// The changes that add a column.
fn added_column(added: &AddedColumn, known: &BTreeMap<&str, &TableSpec>) -> Vec<Change> {
    let table = intern::text(&added.table);
    let mut changes = vec![Change::AddColumn {
        table,
        column: column(&added.column),
    }];
    if let Some(foreign_key) = foreign_key(&added.column, known) {
        changes.push(Change::AddForeignKey { table, foreign_key });
    }
    if let Some(check) = check(&added.column) {
        changes.push(Change::AddCheck { table, check });
    }
    changes
}

/// An index.
fn index(columns: &[String]) -> Index {
    Index {
        columns: intern::texts(columns),
        unique: false,
    }
}

/// A column of the neutral schema.
fn column(spec: &ColumnSpec) -> Column {
    let ty = match spec.kind {
        ColumnType::Uuid
        | ColumnType::Account
        | ColumnType::Course
        | ColumnType::CourseModule
        | ColumnType::Scope => Type::Uuid,
        ColumnType::Text => Type::Varchar(spec.longest()),
        ColumnType::Integer => Type::BigInt,
        ColumnType::Decimal => Type::Numeric(18, 4),
        ColumnType::Boolean => Type::Boolean,
        ColumnType::Date => Type::Date,
        ColumnType::Timestamp => Type::Timestamptz,
        ColumnType::Json => Type::Json("of the plugin"),
    };
    let default = match (&spec.default, spec.kind) {
        (Some(serde_json::Value::Bool(value)), ColumnType::Boolean) => Some(ColumnDefault::Bool(*value)),
        (Some(serde_json::Value::Number(value)), ColumnType::Integer) => {
            value.as_i64().map(ColumnDefault::Int)
        }
        (Some(serde_json::Value::String(value)), ColumnType::Text) => {
            Some(ColumnDefault::Text(intern::text(value)))
        }
        _ => None,
    };
    Column {
        name: intern::text(&spec.name),
        ty,
        nullable: spec.optional,
        default,
    }
}

/// The reference a column is, to the campus or to another table of the plugin: the row goes with what it refers to.
fn foreign_key(spec: &ColumnSpec, known: &BTreeMap<&str, &TableSpec>) -> Option<ForeignKey> {
    let columns = intern::texts([&spec.name]);
    if let Some((module, table)) = spec.kind.refers_to() {
        return Some(ForeignKey {
            columns,
            module: Some(module),
            table,
            references: &["id"],
            on_delete: OnDelete::Cascade,
        });
    }
    let table = spec.references.as_deref()?;
    Some(ForeignKey {
        columns,
        module: None,
        table: intern::text(table),
        references: intern::texts(&known.get(table)?.key),
        on_delete: OnDelete::Cascade,
    })
}

/// The rule of a column that takes only some texts.
fn check(spec: &ColumnSpec) -> Option<Check> {
    (!spec.options.is_empty()).then(|| Check::OneOf(intern::text(&spec.name), intern::texts(&spec.options)))
}
