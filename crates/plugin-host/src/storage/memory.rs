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

//! The tables of a plugin in memory, for its tests: the same answers as the database, but that texts are ordered by
//! their characters and what a row refers to in the campus is not looked for.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use kampus_common::{Error, Result};

use super::{Cell, Comparison, Filter, MAX_ANSWER, Query, Row, Values, Write, too_large};
use crate::schema::{ColumnSpec, ColumnType, Schema, TableSpec};

/// A row kept: every column of its table with its value.
pub type Kept = BTreeMap<String, Cell>;

/// The tables of a plugin, with their rows.
#[derive(Debug, Clone, Default)]
pub struct Tables {
    /// The tables as declared.
    schema: Schema,
    /// The rows of each one.
    rows: BTreeMap<String, Vec<Kept>>,
}

/// The value a row without one gets.
fn default_of(column: &ColumnSpec) -> Cell {
    match &column.default {
        Some(serde_json::Value::Bool(value)) => Cell::Boolean(*value),
        Some(serde_json::Value::Number(value)) => value.as_i64().map_or(Cell::Null, Cell::Integer),
        Some(serde_json::Value::String(value)) => Cell::Text(value.clone()),
        _ => Cell::Null,
    }
}

/// How two values of a column compare; one without a value goes last.
fn compared(a: &Cell, b: &Cell) -> Ordering {
    match (a, b) {
        (Cell::Null, Cell::Null) => Ordering::Equal,
        (Cell::Null, _) => Ordering::Greater,
        (_, Cell::Null) => Ordering::Less,
        (Cell::Uuid(a), Cell::Uuid(b)) => a.cmp(b),
        (Cell::Text(a), Cell::Text(b)) => a.cmp(b),
        (Cell::Integer(a), Cell::Integer(b)) => a.cmp(b),
        (Cell::Decimal(a), Cell::Decimal(b)) => a.cmp(b),
        (Cell::Boolean(a), Cell::Boolean(b)) => a.cmp(b),
        (Cell::Date(a), Cell::Date(b)) => a.cmp(b),
        (Cell::Timestamp(a), Cell::Timestamp(b)) => a.cmp(b),
        _ => Ordering::Equal,
    }
}

/// Whether a row meets a condition; a column without a value meets only the ones about that.
fn meets(row: &Kept, filter: &Filter<'_>) -> bool {
    let value = row.get(&filter.column.name).unwrap_or(&Cell::Null);
    let other = filter.values.first().unwrap_or(&Cell::Null);
    let empty = *value == Cell::Null;
    match filter.comparison {
        Comparison::Eq => value == other,
        Comparison::Ne => value != other,
        Comparison::OneOf => !empty && filter.values.contains(value),
        Comparison::Lt => !empty && compared(value, other).is_lt(),
        Comparison::Le => !empty && compared(value, other).is_le(),
        Comparison::Gt => !empty && compared(value, other).is_gt(),
        Comparison::Ge => !empty && compared(value, other).is_ge(),
        Comparison::Has => match (value, other) {
            (Cell::Text(value), Cell::Text(other)) => value.to_lowercase().contains(&other.to_lowercase()),
            _ => false,
        },
    }
}

/// Whether two rows have the same values in some columns, none of them empty.
fn same(a: &Kept, b: &Kept, columns: &[String]) -> bool {
    columns
        .iter()
        .all(|c| a.get(c) == b.get(c) && a.get(c).is_some_and(|v| *v != Cell::Null))
}

impl Tables {
    /// Empty tables.
    #[must_use]
    pub fn new(schema: Schema) -> Self {
        Self {
            schema,
            rows: BTreeMap::new(),
        }
    }

    /// The rows of a table, in the order they were added.
    #[must_use]
    pub fn rows(&self, table: &str) -> &[Kept] {
        self.rows.get(table).map_or(&[], Vec::as_slice)
    }

    /// The rows of a table that meet some conditions.
    fn matching<'r>(
        &'r self,
        table: &TableSpec,
        filters: &'r [Filter<'_>],
    ) -> impl Iterator<Item = &'r Kept> {
        self.rows
            .get(&table.name)
            .into_iter()
            .flatten()
            .filter(move |row| filters.iter().all(|f| meets(row, f)))
    }

    /// Reads rows.
    ///
    /// # Errors
    ///
    /// `validation` (`storage.answer_too_large`).
    pub fn select(&self, query: &Query<'_>) -> Result<Vec<Row>> {
        let mut found: Vec<&Kept> = self.matching(query.table, &query.filters).collect();
        found.sort_by(|a, b| {
            query
                .order
                .iter()
                .map(|(column, descending)| {
                    let (a, b) = (&a[&column.name], &b[&column.name]);
                    let empty = *a == Cell::Null || *b == Cell::Null;
                    let order = compared(a, b);
                    if *descending && !empty {
                        order.reverse()
                    } else {
                        order
                    }
                })
                .find(|order| order.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        let rows: Vec<Row> = found
            .into_iter()
            .skip(query.offset as usize)
            .take(query.limit as usize)
            .map(|row| query.columns.iter().map(|c| row[&c.name].clone()).collect())
            .collect();
        if rows.iter().flatten().map(Cell::weight).sum::<usize>() > MAX_ANSWER {
            return Err(too_large());
        }
        Ok(rows)
    }

    /// Counts rows.
    #[must_use]
    pub fn count(&self, table: &TableSpec, filters: &[Filter<'_>]) -> u64 {
        self.matching(table, filters).count() as u64
    }

    /// Makes changes in the order given, all or none, and answers how many rows each touched.
    ///
    /// # Errors
    ///
    /// `conflict` for a key that is there (`db.unique_violation`) or a row that refers to nothing
    /// (`db.foreign_key_violation`).
    pub fn write(&mut self, changes: &[&Write<'_>]) -> Result<Vec<u64>> {
        let mut after = self.clone();
        let touched = changes
            .iter()
            .map(|change| after.change(change))
            .collect::<Result<_>>()?;
        *self = after;
        Ok(touched)
    }

    /// Makes one change.
    fn change(&mut self, change: &Write<'_>) -> Result<u64> {
        match change {
            Write::Insert(table, values) => {
                let row = complete(table, values);
                self.settle(table, &row, None)?;
                self.rows.entry(table.name.clone()).or_default().push(row);
                Ok(1)
            }
            Write::Put(table, values) => {
                let row = complete(table, values);
                let rows = self.rows.entry(table.name.clone()).or_default();
                let Some(at) = rows.iter().position(|kept| same(kept, &row, &table.key)) else {
                    return self.change(&Write::Insert(table, values.clone()));
                };
                let mut row = rows[at].clone();
                row.extend(values.iter().map(|(c, v)| (c.name.clone(), v.clone())));
                self.settle(table, &row, Some(at))?;
                self.replace(table, at, row);
                Ok(1)
            }
            Write::Update(table, filters, values) => {
                let count = self.rows.get(&table.name).map_or(0, Vec::len);
                let mut touched = 0;
                for at in 0..count {
                    let kept = &self.rows[&table.name][at];
                    if !filters.iter().all(|f| meets(kept, f)) {
                        continue;
                    }
                    let mut row = kept.clone();
                    row.extend(values.iter().map(|(c, v)| (c.name.clone(), v.clone())));
                    self.settle(table, &row, Some(at))?;
                    self.replace(table, at, row);
                    touched += 1;
                }
                Ok(touched)
            }
            Write::Delete(table, filters) => {
                let gone: Vec<Kept> = self.matching(table, filters).cloned().collect();
                self.remove(&table.name, &gone);
                Ok(gone.len() as u64)
            }
        }
    }

    /// Puts a row in the place of another.
    fn replace(&mut self, table: &TableSpec, at: usize, row: Kept) {
        if let Some(kept) = self.rows.get_mut(&table.name).and_then(|rows| rows.get_mut(at)) {
            *kept = row;
        }
    }

    /// Whether a row fits beside the others, but the one it takes the place of.
    fn settle(&self, table: &TableSpec, row: &Kept, instead: Option<usize>) -> Result<()> {
        let rows = self.rows.get(&table.name).map_or(&[][..], Vec::as_slice);
        let twice = std::iter::once(&table.key).chain(&table.unique).any(|columns| {
            rows.iter()
                .enumerate()
                .any(|(at, kept)| Some(at) != instead && same(kept, row, columns))
        });
        if twice {
            return Err(Error::conflict("db.unique_violation"));
        }
        for column in &table.columns {
            let (Some(target), Some(value)) = (&column.references, row.get(&column.name)) else {
                continue;
            };
            let key = &self.schema.tables[target].key[0];
            let there = self
                .rows
                .get(target)
                .into_iter()
                .flatten()
                .any(|r| r.get(key) == Some(value));
            if *value != Cell::Null && !there {
                return Err(Error::conflict("db.foreign_key_violation"));
            }
        }
        Ok(())
    }

    /// Deletes rows with everything that refers to them.
    fn remove(&mut self, table: &str, gone: &[Kept]) {
        if gone.is_empty() {
            return;
        }
        let Some(spec) = self.schema.tables.get(table).cloned() else {
            return;
        };
        if let Some(rows) = self.rows.get_mut(table) {
            rows.retain(|row| !gone.iter().any(|g| same(g, row, &spec.key)));
        }
        let referring: Vec<(String, String)> = self
            .schema
            .tables
            .values()
            .flat_map(|t| t.columns.iter().map(move |c| (t, c)))
            .filter(|(_, c)| c.references.as_deref() == Some(table))
            .map(|(t, c)| (t.name.clone(), c.name.clone()))
            .collect();
        for (other, column) in referring {
            let held = |row: &Kept| gone.iter().any(|g| g.get(&spec.key[0]) == row.get(&column));
            let with: Vec<Kept> = self
                .rows
                .get(&other)
                .into_iter()
                .flatten()
                .filter(|r| held(r))
                .cloned()
                .collect();
            self.remove(&other, &with);
        }
    }

    /// Does what the campus does when a person is deleted: a row that may be without its account stays without it, and
    /// one that may not goes.
    pub fn forget(&mut self, account: uuid::Uuid) {
        let theirs = Cell::Uuid(account);
        let tables: Vec<TableSpec> = self.schema.tables.values().cloned().collect();
        for table in &tables {
            for column in table.columns.iter().filter(|c| c.kind == ColumnType::Account) {
                let rows = self.rows.entry(table.name.clone()).or_default();
                if column.optional {
                    for value in rows.iter_mut().filter_map(|row| row.get_mut(&column.name)) {
                        if *value == theirs {
                            *value = Cell::Null;
                        }
                    }
                } else {
                    let gone: Vec<Kept> = rows
                        .iter()
                        .filter(|row| row.get(&column.name) == Some(&theirs))
                        .cloned()
                        .collect();
                    self.remove(&table.name, &gone);
                }
            }
        }
    }
}

/// A row with every column: the values given, and the defaults of the rest.
fn complete(table: &TableSpec, values: &Values<'_>) -> Kept {
    let mut row: Kept = table
        .columns
        .iter()
        .map(|c| (c.name.clone(), default_of(c)))
        .collect();
    row.extend(values.iter().map(|(c, v)| (c.name.clone(), v.clone())));
    row
}
