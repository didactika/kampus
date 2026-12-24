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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The tables of the plugin, which need the capability `storage`.
//!
//! ```ignore
//! let mine: Vec<Reminder> = storage::rows("reminders").eq("account", account).ascending("created_at").read()?;
//! storage::apply([storage::insert("reminders", &reminder)?, storage::publish("reminder_added", None, &json!({}))?])?;
//! ```
//!
//! A row is read into a structure with a field for each column, and written from one. A decimal, a date, an instant and
//! an identifier are texts, as in the interface; a column of type `json` holds an object or a list.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value as Json};

use crate::bindings::plugin::kampus::plugin::storage as wit;
use crate::problem::{Problem, ProblemKind, Result};

pub use wit::{Change, Comparison, Value};

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Self {
        Self::Text(value.clone())
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl<T: Into<Self>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

/// The most rows one read answers.
const MOST: u32 = 500;

/// Rows of a table: all of them, until something is asked of a column.
#[must_use]
pub fn rows(table: &str) -> Rows {
    Rows(wit::Selection {
        table: table.to_owned(),
        columns: Vec::new(),
        where_: Vec::new(),
        order: Vec::new(),
        limit: MOST,
        offset: 0,
    })
}

/// Rows of a table.
#[derive(Debug, Clone)]
pub struct Rows(wit::Selection);

impl Rows {
    /// Those whose column compares so with a value.
    #[must_use]
    pub fn only(mut self, column: &str, comparison: Comparison, value: impl Into<Value>) -> Self {
        self.0.where_.push(wit::Condition {
            column: column.to_owned(),
            comparison,
            values: vec![value.into()],
        });
        self
    }

    /// Those whose column is a value; `None::<&str>` for those that have none.
    #[must_use]
    pub fn eq(self, column: &str, value: impl Into<Value>) -> Self {
        self.only(column, Comparison::Eq, value)
    }

    /// Those whose column is one of some values.
    #[must_use]
    pub fn one_of<V: Into<Value>>(mut self, column: &str, values: impl IntoIterator<Item = V>) -> Self {
        self.0.where_.push(wit::Condition {
            column: column.to_owned(),
            comparison: Comparison::OneOf,
            values: values.into_iter().map(Into::into).collect(),
        });
        self
    }

    /// In the order of a column, the smallest first.
    #[must_use]
    pub fn ascending(mut self, column: &str) -> Self {
        self.0.order.push(wit::Order {
            column: column.to_owned(),
            descending: false,
        });
        self
    }

    /// In the order of a column, the largest first.
    #[must_use]
    pub fn descending(mut self, column: &str) -> Self {
        self.0.order.push(wit::Order {
            column: column.to_owned(),
            descending: true,
        });
        self
    }

    /// So many at most, once the first ones are left out.
    #[must_use]
    pub fn page(mut self, limit: u32, offset: u32) -> Self {
        self.0.limit = limit;
        self.0.offset = offset;
        self
    }

    /// Reads them: 500 at most.
    ///
    /// # Errors
    ///
    /// What the campus refuses, and `internal` for a row that does not fit the structure.
    pub fn read<T: DeserializeOwned>(&self) -> Result<Vec<T>> {
        wit::select(&self.0)?.into_iter().map(structure).collect()
    }

    /// Reads the first one.
    ///
    /// # Errors
    ///
    /// As [`Rows::read`].
    pub fn first<T: DeserializeOwned>(self) -> Result<Option<T>> {
        Ok(self.page(1, 0).read()?.pop())
    }

    /// Counts them, whatever their page.
    ///
    /// # Errors
    ///
    /// What the campus refuses.
    pub fn count(&self) -> Result<u64> {
        wit::count(&self.0.table, &self.0.where_)
    }

    /// The change that gives them other values; something has to be asked of a column first.
    ///
    /// # Errors
    ///
    /// `internal` for values that are not an object.
    pub fn update(self, values: &impl Serialize) -> Result<Change> {
        Ok(Change::Update(wit::ChangedRows {
            table: self.0.table,
            where_: self.0.where_,
            values: cells(values)?,
        }))
    }

    /// The change that deletes them; something has to be asked of a column first.
    #[must_use]
    pub fn delete(self) -> Change {
        Change::Delete(wit::RemovedRows {
            table: self.0.table,
            where_: self.0.where_,
        })
    }
}

/// The change that adds a row; `conflict` when one with its key is there.
///
/// # Errors
///
/// `internal` for a row that is not an object.
pub fn insert(table: &str, row: &impl Serialize) -> Result<Change> {
    Ok(Change::Insert(wit::NewRow {
        table: table.to_owned(),
        values: cells(row)?,
    }))
}

/// The change that adds a row, or gives its values to the one that has its key.
///
/// # Errors
///
/// `internal` for a row that is not an object.
pub fn put(table: &str, row: &impl Serialize) -> Result<Change> {
    Ok(Change::Put(wit::NewRow {
        table: table.to_owned(),
        values: cells(row)?,
    }))
}

/// The change that tells the campus of an event the manifest declares, when the others stay. It needs the capability
/// `events`.
///
/// # Errors
///
/// `internal` for a payload that cannot be written.
pub fn publish(name: &str, object: Option<&str>, payload: &impl Serialize) -> Result<Change> {
    Ok(Change::Publish(wit::Event {
        name: name.to_owned(),
        object: object.map(ToOwned::to_owned),
        payload: document(payload)?,
    }))
}

/// The change that runs a job of the manifest later, when the others stay. It needs the capability `jobs`, and its
/// payload holds identifiers and nothing personal.
///
/// # Errors
///
/// `internal` for a payload that cannot be written.
pub fn enqueue(name: &str, payload: &impl Serialize, delay_seconds: u32) -> Result<Change> {
    Ok(Change::Enqueue(wit::Job {
        name: name.to_owned(),
        payload: document(payload)?,
        delay: delay_seconds,
    }))
}

/// Makes changes, all or none, and answers how many rows each one touched.
///
/// # Errors
///
/// What the campus refuses; nothing is changed then.
pub fn apply(changes: impl IntoIterator<Item = Change>) -> Result<Vec<u64>> {
    wit::apply(&changes.into_iter().collect::<Vec<_>>())
}

/// Something that could not be written as the campus takes it.
fn unwritten() -> Problem {
    Problem::new(ProblemKind::Internal, "storage.unwritten")
}

/// A document as the campus takes it.
fn document(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|_| unwritten())
}

/// The columns of a row, from a structure.
fn cells(row: &impl Serialize) -> Result<Vec<wit::Cell>> {
    let Ok(Json::Object(row)) = serde_json::to_value(row) else {
        return Err(unwritten());
    };
    row.into_iter()
        .map(|(column, value)| {
            let value = match value {
                Json::Null => Value::Null,
                Json::Bool(value) => Value::Boolean(value),
                Json::Number(number) => number
                    .as_i64()
                    .map_or_else(|| Value::Text(number.to_string()), Value::Integer),
                Json::String(text) => Value::Text(text),
                Json::Array(_) | Json::Object(_) => Value::Json(value.to_string()),
            };
            Ok(wit::Cell { column, value })
        })
        .collect()
}

/// A structure, from the columns of a row.
fn structure<T: DeserializeOwned>(row: Vec<wit::Cell>) -> Result<T> {
    let row: Map<String, Json> = row
        .into_iter()
        .map(|cell| {
            let value = match cell.value {
                Value::Null => Json::Null,
                Value::Text(text) => Json::String(text),
                Value::Integer(value) => Json::from(value),
                Value::Boolean(value) => Json::from(value),
                Value::Json(text) => serde_json::from_str(&text).unwrap_or_default(),
            };
            (cell.column, value)
        })
        .collect();
    serde_json::from_value(Json::Object(row))
        .map_err(|_| Problem::new(ProblemKind::Internal, "storage.row_unexpected"))
}
