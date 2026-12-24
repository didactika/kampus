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

//! What a plugin asks of its tables, checked against the tables its manifest declares: a table, a column or a type that
//! is not there is an error of the plugin, and nothing it writes ever becomes part of a statement. What passes the
//! check is typed, and is carried out by [`postgres`] in a campus and by [`memory`] in the tests of a plugin.

mod check;
pub mod memory;
pub mod postgres;

use std::time::Duration;

use kampus_common::{Error, FieldError};
use rust_decimal::Decimal;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{Date, OffsetDateTime, UtcOffset};
use uuid::Uuid;

use crate::engine::bindings::kampus::plugin::storage as wit;
use crate::schema::{ColumnSpec, TableSpec};

pub use check::{changes, count, event, job, selection};

/// The most rows one read answers.
pub const MAX_ROWS: u32 = 500;

/// The most rows one read leaves out first: a plugin that goes further asks for what comes after a value.
pub const MAX_OFFSET: u32 = 100_000;

/// The most changes made at once.
pub const MAX_CHANGES: usize = 500;

/// The most conditions of a read or a change.
pub const MAX_CONDITIONS: usize = 20;

/// The most values of a condition.
pub const MAX_VALUES: usize = 500;

/// The largest answer to a read, in bytes.
pub const MAX_ANSWER: usize = 4 * 1024 * 1024;

/// The largest payload of an event or of a job, in bytes.
pub const MAX_PAYLOAD: usize = 64 * 1024;

/// The longest wait of a job.
pub const MAX_DELAY: Duration = Duration::from_hours(24 * 30);

/// A value of a column, of its type.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// No value.
    Null,
    /// An identifier.
    Uuid(Uuid),
    /// A text.
    Text(String),
    /// A whole number.
    Integer(i64),
    /// A number with decimals.
    Decimal(Decimal),
    /// Yes or no.
    Boolean(bool),
    /// A day.
    Date(Date),
    /// An instant.
    Timestamp(OffsetDateTime),
    /// A document.
    Json(serde_json::Value),
}

impl Cell {
    /// About how many bytes it takes, to bound an answer.
    #[must_use]
    pub fn weight(&self) -> usize {
        match self {
            Self::Text(text) => text.len() + 16,
            Self::Json(value) => value.to_string().len() + 16,
            _ => 32,
        }
    }

    /// The value as the plugin receives it.
    #[must_use]
    pub fn to_wit(&self) -> wit::Value {
        match self {
            Self::Null => wit::Value::Null,
            Self::Uuid(value) => wit::Value::Text(value.to_string()),
            Self::Text(value) => wit::Value::Text(value.clone()),
            Self::Integer(value) => wit::Value::Integer(*value),
            Self::Decimal(value) => wit::Value::Text(value.normalize().to_string()),
            Self::Boolean(value) => wit::Value::Boolean(*value),
            Self::Date(value) => wit::Value::Text(
                value
                    .format(format_description!("[year]-[month]-[day]"))
                    .unwrap_or_default(),
            ),
            Self::Timestamp(value) => wit::Value::Text(
                value
                    .to_offset(UtcOffset::UTC)
                    .format(&Rfc3339)
                    .unwrap_or_default(),
            ),
            Self::Json(value) => wit::Value::Json(value.to_string()),
        }
    }
}

/// A row of an answer, in the order of the columns asked for.
pub type Row = Vec<Cell>;

/// How a column is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// The same.
    Eq,
    /// Another.
    Ne,
    /// Less.
    Lt,
    /// Less, or the same.
    Le,
    /// More.
    Gt,
    /// More, or the same.
    Ge,
    /// One of several.
    OneOf,
    /// A text that holds another.
    Has,
}

/// A condition on a column. Only [`Comparison::Eq`] and [`Comparison::Ne`] take [`Cell::Null`], and only
/// [`Comparison::OneOf`] takes more than one value.
#[derive(Debug, Clone)]
pub struct Filter<'s> {
    /// The column.
    pub column: &'s ColumnSpec,
    /// How it is compared.
    pub comparison: Comparison,
    /// What with.
    pub values: Vec<Cell>,
}

/// A read.
#[derive(Debug, Clone)]
pub struct Query<'s> {
    /// The table.
    pub table: &'s TableSpec,
    /// The columns to answer.
    pub columns: Vec<&'s ColumnSpec>,
    /// The rows to read.
    pub filters: Vec<Filter<'s>>,
    /// Their order, which always ends in the key: a column, and whether the largest goes first.
    pub order: Vec<(&'s ColumnSpec, bool)>,
    /// How many rows at most.
    pub limit: u32,
    /// How many rows to leave out first.
    pub offset: u32,
}

/// The values of some columns.
pub type Values<'s> = Vec<(&'s ColumnSpec, Cell)>;

/// A change of a table.
#[derive(Debug, Clone)]
pub enum Write<'s> {
    /// Adds a row.
    Insert(&'s TableSpec, Values<'s>),
    /// Adds a row, or changes the one with its key.
    Put(&'s TableSpec, Values<'s>),
    /// Changes the rows that match.
    Update(&'s TableSpec, Vec<Filter<'s>>, Values<'s>),
    /// Deletes the rows that match.
    Delete(&'s TableSpec, Vec<Filter<'s>>),
}

/// An event to publish.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Its name, as the plugin declares it.
    pub name: String,
    /// What it is about.
    pub object: Option<Uuid>,
    /// What happened: an object with declared fields.
    pub payload: serde_json::Value,
}

/// A job to run later.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// Its name, as the plugin declares it.
    pub name: String,
    /// What it works on.
    pub payload: serde_json::Value,
    /// How long it waits.
    pub delay: Duration,
}

/// One change of a list that is made whole or not at all.
#[derive(Debug, Clone)]
pub enum Change<'s> {
    /// A change of a table.
    Write(Write<'s>),
    /// An event told when the changes stay.
    Publish(Event),
    /// A job that runs when the changes stay.
    Enqueue(Job),
}

/// The error of something of storage that is not right.
fn wrong(field: impl Into<String>, rule: &str) -> Error {
    Error::validation("storage.invalid", vec![FieldError::new(field, rule)])
}

/// The error of an answer past its size.
fn too_large() -> Error {
    Error::validation(
        "storage.answer_too_large",
        vec![FieldError::new("limit", "range")],
    )
}
