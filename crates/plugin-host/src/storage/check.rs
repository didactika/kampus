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

//! Checking what a plugin asks of its tables, its events and its jobs against its manifest.

use std::collections::BTreeSet;
use std::time::Duration;

use kampus_common::{Error, Result};
use rust_decimal::Decimal;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::{
    Cell, Change, Comparison, Event, Filter, Job, MAX_CHANGES, MAX_CONDITIONS, MAX_DELAY, MAX_OFFSET,
    MAX_PAYLOAD, MAX_ROWS, MAX_VALUES, Query, Values, Write, wrong,
};
use crate::engine::bindings::kampus::plugin::storage as wit;
use crate::manifest::Manifest;
use crate::schema::{ColumnSpec, ColumnType, MAX_JSON, Schema, TableSpec};

/// The largest number of a column of decimals.
const MAX_DECIMAL: i64 = 99_999_999_999_999;

/// A table of the plugin.
fn table<'s>(schema: &'s Schema, name: &str) -> Result<&'s TableSpec> {
    schema
        .tables
        .get(name)
        .ok_or_else(|| Error::not_found("storage.table_unknown").with_param("table", clip(name)))
}

/// A column of a table.
fn column<'s>(table: &'s TableSpec, name: &str) -> Result<&'s ColumnSpec> {
    table
        .columns
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| wrong(format!("{}.{}", table.name, clip(name)), "column"))
}

/// A name a plugin wrote, short enough to answer it.
fn clip(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(63).collect()
}

/// A value as the type of its column.
fn cell(column: &ColumnSpec, value: &wit::Value) -> Result<Cell> {
    let rule = |rule: &str| wrong(column.name.clone(), rule);
    match (value, column.kind) {
        (wit::Value::Null, _) => Ok(Cell::Null),
        (wit::Value::Integer(value), ColumnType::Integer) => Ok(Cell::Integer(*value)),
        (wit::Value::Integer(value), ColumnType::Decimal) => {
            decimal(Decimal::from(*value)).ok_or_else(|| rule("range"))
        }
        (wit::Value::Boolean(value), ColumnType::Boolean) => Ok(Cell::Boolean(*value)),
        (wit::Value::Json(text), ColumnType::Json) => {
            if text.len() > MAX_JSON {
                return Err(rule("length"));
            }
            let value = serde_json::from_str(text).map_err(|_| rule("json"))?;
            if holds_nul(&value) {
                Err(rule("text"))
            } else {
                Ok(Cell::Json(value))
            }
        }
        (wit::Value::Text(text), ColumnType::Text) => {
            if text.contains('\0') {
                return Err(rule("text"));
            }
            Ok(Cell::Text(text.clone()))
        }
        (wit::Value::Text(text), ColumnType::Decimal) => Decimal::from_str_exact(text)
            .ok()
            .and_then(decimal)
            .ok_or_else(|| rule("decimal")),
        (wit::Value::Text(text), ColumnType::Date) => {
            Date::parse(text, format_description!("[year]-[month]-[day]"))
                .map(Cell::Date)
                .map_err(|_| rule("date"))
        }
        (wit::Value::Text(text), ColumnType::Timestamp) => {
            instant(text).map(Cell::Timestamp).ok_or_else(|| rule("instant"))
        }
        (
            wit::Value::Text(text),
            ColumnType::Uuid
            | ColumnType::Account
            | ColumnType::Course
            | ColumnType::CourseModule
            | ColumnType::Scope,
        ) => Uuid::parse_str(text).map(Cell::Uuid).map_err(|_| rule("uuid")),
        _ => Err(rule("type")),
    }
}

/// A number the column keeps whole.
fn decimal(value: Decimal) -> Option<Cell> {
    let value = value.normalize();
    (value.scale() <= 4 && value.abs() <= Decimal::from(MAX_DECIMAL)).then_some(Cell::Decimal(value))
}

/// An instant, to the microsecond, as the database keeps it.
fn instant(text: &str) -> Option<OffsetDateTime> {
    let at = OffsetDateTime::parse(text, &Rfc3339).ok()?;
    let at = at.to_offset(time::UtcOffset::UTC);
    at.replace_microsecond(at.microsecond()).ok()
}

/// Whether a document holds a null character, which the database does not keep.
fn holds_nul(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::String(text) => text.contains('\0'),
        serde_json::Value::Array(items) => items.iter().any(holds_nul),
        serde_json::Value::Object(fields) => fields.iter().any(|(k, v)| k.contains('\0') || holds_nul(v)),
        _ => false,
    }
}

/// The conditions of a read or a change.
fn filters<'s>(table: &'s TableSpec, conditions: &[wit::Condition]) -> Result<Vec<Filter<'s>>> {
    if conditions.len() > MAX_CONDITIONS {
        return Err(wrong("where", "length"));
    }
    conditions
        .iter()
        .map(|condition| filter(table, condition))
        .collect()
}

/// One condition: its comparison makes sense for the column, and takes as many values as it says.
fn filter<'s>(table: &'s TableSpec, condition: &wit::Condition) -> Result<Filter<'s>> {
    let column = column(table, &condition.column)?;
    let comparison = match condition.comparison {
        wit::Comparison::Eq => Comparison::Eq,
        wit::Comparison::Ne => Comparison::Ne,
        wit::Comparison::Lt => Comparison::Lt,
        wit::Comparison::Le => Comparison::Le,
        wit::Comparison::Gt => Comparison::Gt,
        wit::Comparison::Ge => Comparison::Ge,
        wit::Comparison::OneOf => Comparison::OneOf,
        wit::Comparison::Has => Comparison::Has,
    };
    let field = || format!("where.{}", column.name);
    let many = condition.values.len();
    let holds = if comparison == Comparison::OneOf {
        many <= MAX_VALUES
    } else {
        many == 1
    };
    if !holds {
        return Err(wrong(field(), "length"));
    }
    let values: Vec<Cell> = condition
        .values
        .iter()
        .map(|v| cell(column, v))
        .collect::<Result<_>>()?;
    let nothing = values.contains(&Cell::Null);
    let allowed = match comparison {
        Comparison::Eq | Comparison::Ne => nothing || column.kind != ColumnType::Json,
        Comparison::OneOf => !nothing && column.kind != ColumnType::Json,
        Comparison::Has => !nothing && column.kind == ColumnType::Text,
        _ => !nothing && !matches!(column.kind, ColumnType::Json | ColumnType::Boolean),
    };
    if !allowed {
        return Err(wrong(field(), "comparison"));
    }
    Ok(Filter {
        column,
        comparison,
        values,
    })
}

/// The values of a row to keep: each column once, none empty that may not be, and each within its length and options.
fn values<'s>(table: &'s TableSpec, row: &[wit::Cell]) -> Result<Values<'s>> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::with_capacity(row.len().min(table.columns.len()));
    for given in row {
        let column = column(table, &given.column)?;
        if !seen.insert(column.name.as_str()) {
            return Err(wrong(column.name.clone(), "unique"));
        }
        let value = cell(column, &given.value)?;
        if value == Cell::Null && !column.optional {
            return Err(wrong(column.name.clone(), "required"));
        }
        if let Cell::Text(text) = &value {
            if text.chars().count() > usize::from(column.longest()) {
                return Err(wrong(column.name.clone(), "length"));
            }
            if !column.options.is_empty() && !column.options.contains(text) {
                return Err(wrong(column.name.clone(), "one_of"));
            }
        }
        found.push((column, value));
    }
    Ok(found)
}

/// A row to add: every column that has to have a value has one, and its key is given.
fn new_row<'s>(table: &'s TableSpec, row: &[wit::Cell]) -> Result<Values<'s>> {
    let found = values(table, row)?;
    let given = |name: &String| found.iter().any(|(c, _)| c.name == *name);
    for column in &table.columns {
        let must = (!column.optional && column.default.is_none()) || table.key.contains(&column.name);
        if must && !given(&column.name) {
            return Err(wrong(column.name.clone(), "required"));
        }
    }
    Ok(found)
}

/// Checks a read.
///
/// # Errors
///
/// `not_found` (`storage.table_unknown`), or `validation` (`storage.invalid`) naming what is wrong.
pub fn selection<'s>(schema: &'s Schema, asked: &wit::Selection) -> Result<Query<'s>> {
    let table = table(schema, &asked.table)?;
    let columns = if asked.columns.is_empty() {
        table.columns.iter().collect()
    } else if asked.columns.len() <= table.columns.len() {
        asked
            .columns
            .iter()
            .map(|name| column(table, name))
            .collect::<Result<_>>()?
    } else {
        return Err(wrong("columns", "length"));
    };
    if asked.limit == 0 || asked.limit > MAX_ROWS {
        return Err(wrong("limit", "range"));
    }
    if asked.offset > MAX_OFFSET {
        return Err(wrong("offset", "range"));
    }
    let mut order: Vec<(&ColumnSpec, bool)> = Vec::new();
    if asked.order.len() > 5 {
        return Err(wrong("order", "length"));
    }
    for by in &asked.order {
        let column = column(table, &by.column)?;
        if column.kind == ColumnType::Json || order.iter().any(|(c, _)| c.name == column.name) {
            return Err(wrong(format!("order.{}", column.name), "column"));
        }
        order.push((column, by.descending));
    }
    for name in &table.key {
        if !order.iter().any(|(c, _)| c.name == *name) {
            order.push((column(table, name)?, false));
        }
    }
    Ok(Query {
        table,
        columns,
        filters: filters(table, &asked.where_)?,
        order,
        limit: asked.limit,
        offset: asked.offset,
    })
}

/// Checks what to count.
///
/// # Errors
///
/// As [`selection`].
pub fn count<'s>(
    schema: &'s Schema,
    name: &str,
    conditions: &[wit::Condition],
) -> Result<(&'s TableSpec, Vec<Filter<'s>>)> {
    let table = table(schema, name)?;
    Ok((table, filters(table, conditions)?))
}

/// Checks some changes.
///
/// # Errors
///
/// As [`selection`]; the changes that touch every row of a table are refused.
pub fn changes<'s>(
    manifest: &Manifest,
    schema: &'s Schema,
    asked: &[wit::Change],
) -> Result<Vec<Change<'s>>> {
    if asked.is_empty() || asked.len() > MAX_CHANGES {
        return Err(wrong("changes", "length"));
    }
    asked.iter().map(|one| change(manifest, schema, one)).collect()
}

/// Checks one change.
fn change<'s>(manifest: &Manifest, schema: &'s Schema, asked: &wit::Change) -> Result<Change<'s>> {
    let some = |found: Vec<Filter<'s>>| {
        if found.is_empty() {
            Err(wrong("where", "required"))
        } else {
            Ok(found)
        }
    };
    Ok(match asked {
        wit::Change::Insert(row) => {
            let table = table(schema, &row.table)?;
            Change::Write(Write::Insert(table, new_row(table, &row.values)?))
        }
        wit::Change::Put(row) => {
            let table = table(schema, &row.table)?;
            Change::Write(Write::Put(table, new_row(table, &row.values)?))
        }
        wit::Change::Update(rows) => {
            let table = table(schema, &rows.table)?;
            let given = values(table, &rows.values)?;
            if given.is_empty() {
                return Err(wrong("values", "required"));
            }
            if let Some((column, _)) = given.iter().find(|(c, _)| table.key.contains(&c.name)) {
                return Err(wrong(column.name.clone(), "key"));
            }
            Change::Write(Write::Update(table, some(filters(table, &rows.where_)?)?, given))
        }
        wit::Change::Delete(rows) => {
            let table = table(schema, &rows.table)?;
            Change::Write(Write::Delete(table, some(filters(table, &rows.where_)?)?))
        }
        wit::Change::Publish(told) => Change::Publish(event(manifest, told)?),
        wit::Change::Enqueue(work) => Change::Enqueue(job(manifest, work)?),
    })
}

/// A document within its size.
fn payload(text: &str) -> Result<serde_json::Value> {
    if text.len() > MAX_PAYLOAD {
        return Err(wrong("payload", "length"));
    }
    let value = serde_json::from_str(text).map_err(|_| wrong("payload", "json"))?;
    if holds_nul(&value) {
        Err(wrong("payload", "text"))
    } else {
        Ok(value)
    }
}

/// Checks an event: declared, with an object that has only declared fields.
///
/// # Errors
///
/// `not_found` (`events.unknown`) and `validation` (`storage.invalid`).
pub fn event(manifest: &Manifest, told: &wit::Event) -> Result<Event> {
    let spec = manifest
        .events
        .iter()
        .find(|e| e.name == told.name)
        .ok_or_else(|| Error::not_found("events.unknown").with_param("event", clip(&told.name)))?;
    let payload = payload(&told.payload)?;
    let fields = payload.as_object().ok_or_else(|| wrong("payload", "object"))?;
    if let Some(name) = fields.keys().find(|name| !spec.fields.contains(name)) {
        return Err(wrong(format!("payload.{}", clip(name)), "one_of"));
    }
    let object = told.object.as_deref().map(Uuid::parse_str).transpose();
    Ok(Event {
        name: spec.name.clone(),
        object: object.map_err(|_| wrong("object", "uuid"))?,
        payload,
    })
}

/// Checks a job: declared, and to run within a month.
///
/// # Errors
///
/// `not_found` (`jobs.unknown`) and `validation` (`storage.invalid`).
pub fn job(manifest: &Manifest, work: &wit::Job) -> Result<Job> {
    let spec = manifest
        .jobs
        .iter()
        .find(|j| j.name == work.name)
        .ok_or_else(|| Error::not_found("jobs.unknown").with_param("job", clip(&work.name)))?;
    let delay = Duration::from_secs(u64::from(work.delay));
    if delay > MAX_DELAY {
        return Err(wrong("delay", "range"));
    }
    Ok(Job {
        name: spec.name.clone(),
        payload: payload(&work.payload)?,
        delay,
    })
}
