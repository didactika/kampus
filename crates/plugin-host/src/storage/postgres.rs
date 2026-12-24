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

//! Carrying out what a plugin asks of its tables in the database of the campus. Names come from the manifest, which
//! takes only letters, digits and `_`; every value is a parameter.

use futures_util::TryStreamExt;
use kampus_common::{Error, Result};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Postgres, QueryBuilder, Row as _};

use super::{Cell, Comparison, Filter, MAX_ANSWER, Query, Row, Values, Write, too_large};
use crate::schema::{ColumnSpec, ColumnType, TableSpec};

/// A name, quoted.
fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

/// The names of some columns, quoted and separated.
fn listed<'c>(columns: impl IntoIterator<Item = &'c ColumnSpec>) -> String {
    let names: Vec<String> = columns.into_iter().map(|c| quoted(&c.name)).collect();
    names.join(", ")
}

/// Adds a value as a parameter, with the type of its column.
fn bind(to: &mut QueryBuilder<Postgres>, column: &ColumnSpec, value: &Cell) {
    match (value, column.kind) {
        (Cell::Null, kind) => {
            to.push(match kind {
                ColumnType::Text => "null::text",
                ColumnType::Integer => "null::bigint",
                ColumnType::Decimal => "null::numeric",
                ColumnType::Boolean => "null::boolean",
                ColumnType::Date => "null::date",
                ColumnType::Timestamp => "null::timestamptz",
                ColumnType::Json => "null::jsonb",
                _ => "null::uuid",
            });
        }
        (Cell::Uuid(value), _) => drop(to.push_bind(*value)),
        (Cell::Text(value), _) => drop(to.push_bind(value.clone())),
        (Cell::Integer(value), _) => drop(to.push_bind(*value)),
        (Cell::Decimal(value), _) => drop(to.push_bind(*value)),
        (Cell::Boolean(value), _) => drop(to.push_bind(*value)),
        (Cell::Date(value), _) => drop(to.push_bind(*value)),
        (Cell::Timestamp(value), _) => drop(to.push_bind(*value)),
        (Cell::Json(value), _) => drop(to.push_bind(value.clone())),
    }
}

/// Adds the conditions, which hold all at once.
fn conditions(to: &mut QueryBuilder<Postgres>, filters: &[Filter<'_>]) {
    for (at, filter) in filters.iter().enumerate() {
        to.push(if at == 0 { " where " } else { " and " });
        let name = quoted(&filter.column.name);
        let first = filter.values.first().unwrap_or(&Cell::Null);
        let operator = match (filter.comparison, first) {
            (Comparison::OneOf, _) => {
                one_of(to, &name, filter);
                continue;
            }
            (Comparison::Has, _) => {
                to.push(format!("strpos(lower({name}), lower("));
                bind(to, filter.column, first);
                to.push(")) > 0");
                continue;
            }
            (Comparison::Eq, Cell::Null) => {
                to.push(format!("{name} is null"));
                continue;
            }
            (Comparison::Ne, Cell::Null) => {
                to.push(format!("{name} is not null"));
                continue;
            }
            (Comparison::Eq, _) => "=",
            (Comparison::Ne, _) => "is distinct from",
            (Comparison::Lt, _) => "<",
            (Comparison::Le, _) => "<=",
            (Comparison::Gt, _) => ">",
            (Comparison::Ge, _) => ">=",
        };
        to.push(format!("{name} {operator} "));
        bind(to, filter.column, first);
    }
}

/// Adds the condition of a column that is one of several values, which no row meets when there are none.
fn one_of(to: &mut QueryBuilder<Postgres>, name: &str, filter: &Filter<'_>) {
    if filter.values.is_empty() {
        to.push("false");
        return;
    }
    to.push(format!("{name} in ("));
    for (at, value) in filter.values.iter().enumerate() {
        if at > 0 {
            to.push(", ");
        }
        bind(to, filter.column, value);
    }
    to.push(")");
}

/// A column of a row read.
fn read(row: &PgRow, at: usize, column: &ColumnSpec) -> Result<Cell> {
    let cell = match column.kind {
        ColumnType::Text => row.try_get::<Option<String>, _>(at).map(|v| v.map(Cell::Text)),
        ColumnType::Integer => row.try_get::<Option<i64>, _>(at).map(|v| v.map(Cell::Integer)),
        ColumnType::Decimal => row.try_get(at).map(|v: Option<_>| v.map(Cell::Decimal)),
        ColumnType::Boolean => row.try_get::<Option<bool>, _>(at).map(|v| v.map(Cell::Boolean)),
        ColumnType::Date => row.try_get(at).map(|v: Option<_>| v.map(Cell::Date)),
        ColumnType::Timestamp => row.try_get(at).map(|v: Option<_>| v.map(Cell::Timestamp)),
        ColumnType::Json => row.try_get(at).map(|v: Option<_>| v.map(Cell::Json)),
        _ => row.try_get(at).map(|v: Option<_>| v.map(Cell::Uuid)),
    };
    cell.map(|value| value.unwrap_or(Cell::Null))
        .map_err(|error| Error::internal("storage.row").with_source(error))
}

/// Reads rows, and stops as soon as they are more than an answer holds.
///
/// # Errors
///
/// `validation` (`storage.answer_too_large`), and `unavailable` when the database fails or takes too long.
pub async fn select(on: &mut PgConnection, schema: &str, query: &Query<'_>) -> Result<Vec<Row>> {
    let columns = listed(query.columns.iter().copied());
    let mut sql = QueryBuilder::new(format!(
        "select {columns} from {schema}.{}",
        quoted(&query.table.name)
    ));
    conditions(&mut sql, &query.filters);
    for (at, (column, descending)) in query.order.iter().enumerate() {
        sql.push(if at == 0 { " order by " } else { ", " });
        sql.push(quoted(&column.name));
        sql.push(if *descending {
            " desc nulls last"
        } else {
            " asc nulls last"
        });
    }
    sql.push(" limit ").push_bind(i64::from(query.limit));
    sql.push(" offset ").push_bind(i64::from(query.offset));
    let mut rows = sql.build().persistent(false).fetch(on);
    let mut found = Vec::new();
    let mut weight = 0;
    while let Some(row) = rows.try_next().await.map_err(kampus_db::classify)? {
        let cells: Row = query
            .columns
            .iter()
            .enumerate()
            .map(|(at, column)| read(&row, at, column))
            .collect::<Result<_>>()?;
        weight += cells.iter().map(Cell::weight).sum::<usize>();
        if weight > MAX_ANSWER {
            return Err(too_large());
        }
        found.push(cells);
    }
    Ok(found)
}

/// Counts rows.
///
/// # Errors
///
/// `unavailable` when the database fails or takes too long.
pub async fn count(
    on: &mut PgConnection,
    schema: &str,
    table: &TableSpec,
    filters: &[Filter<'_>],
) -> Result<u64> {
    let mut sql = QueryBuilder::new(format!("select count(*) from {schema}.{}", quoted(&table.name)));
    conditions(&mut sql, filters);
    let count: i64 = sql
        .build_query_scalar()
        .persistent(false)
        .fetch_one(on)
        .await
        .map_err(kampus_db::classify)?;
    Ok(u64::try_from(count).unwrap_or(0))
}

/// Makes changes in the order given, inside the transaction of the caller, and answers how many rows each touched. Rows
/// added one after another to the same table go in one statement.
///
/// # Errors
///
/// `conflict` for a key that is there (`db.unique_violation`) or a row that refers to nothing
/// (`db.foreign_key_violation`), and `unavailable` when the database fails or takes too long.
pub async fn write(on: &mut PgConnection, schema: &str, changes: &[&Write<'_>]) -> Result<Vec<u64>> {
    let mut touched = Vec::with_capacity(changes.len());
    let mut at = 0;
    while at < changes.len() {
        let run = run_of(&changes[at..]);
        let mut sql = statement(schema, &changes[at..at + run]);
        let done = sql
            .build()
            .persistent(false)
            .execute(&mut *on)
            .await
            .map_err(kampus_db::classify)?;
        if run > 1 {
            touched.extend(std::iter::repeat_n(1, run));
        } else {
            touched.push(done.rows_affected());
        }
        at += run;
    }
    Ok(touched)
}

/// How many of the first changes go in one statement: rows added to the same table with the same columns, and never two
/// with one key when the second would change the first.
fn run_of(changes: &[&Write<'_>]) -> usize {
    let (Some(first), true) = (changes.first(), changes.len() > 1) else {
        return 1;
    };
    let (Write::Insert(table, columns) | Write::Put(table, columns)) = first else {
        return 1;
    };
    let same = |values: &Values<'_>| {
        values.len() == columns.len()
            && values
                .iter()
                .zip(columns)
                .all(|((a, _), (b, _))| a.name == b.name)
    };
    let mut keys: Vec<Vec<&Cell>> = Vec::new();
    let mut run = 0;
    for change in changes {
        let values = match (first, change) {
            (Write::Insert(..), Write::Insert(other, values))
            | (Write::Put(..), Write::Put(other, values))
                if other.name == table.name && same(values) =>
            {
                values
            }
            _ => break,
        };
        if matches!(first, Write::Put(..)) {
            let key = values
                .iter()
                .filter(|(c, _)| table.key.contains(&c.name))
                .map(|(_, v)| v)
                .collect();
            if keys.contains(&key) {
                break;
            }
            keys.push(key);
        }
        run += 1;
    }
    run.max(1)
}

/// The statement of some changes that go together.
fn statement(schema: &str, changes: &[&Write<'_>]) -> QueryBuilder<Postgres> {
    let mut sql = QueryBuilder::new("");
    match changes.first() {
        Some(Write::Insert(table, values)) => added(&mut sql, schema, table, values, changes),
        Some(Write::Put(table, values)) => {
            added(&mut sql, schema, table, values, changes);
            let key = listed(table.columns.iter().filter(|c| table.key.contains(&c.name)));
            let set: Vec<String> = values
                .iter()
                .map(|(c, _)| format!("{0} = excluded.{0}", quoted(&c.name)))
                .collect();
            sql.push(format!(" on conflict ({key}) do update set {}", set.join(", ")));
        }
        Some(Write::Update(table, filters, values)) => {
            sql.push(format!("update {schema}.{} set ", quoted(&table.name)));
            for (at, (column, value)) in values.iter().enumerate() {
                sql.push(if at == 0 { "" } else { ", " });
                sql.push(format!("{} = ", quoted(&column.name)));
                bind(&mut sql, column, value);
            }
            conditions(&mut sql, filters);
        }
        Some(Write::Delete(table, filters)) => {
            sql.push(format!("delete from {schema}.{}", quoted(&table.name)));
            conditions(&mut sql, filters);
        }
        None => {}
    }
    sql
}

/// The rows some changes add.
fn added(
    sql: &mut QueryBuilder<Postgres>,
    schema: &str,
    table: &TableSpec,
    columns: &Values<'_>,
    changes: &[&Write<'_>],
) {
    let names = listed(columns.iter().map(|(c, _)| *c));
    sql.push(format!(
        "insert into {schema}.{} ({names}) values ",
        quoted(&table.name)
    ));
    for (row, change) in changes.iter().enumerate() {
        let (Write::Insert(_, values) | Write::Put(_, values)) = change else {
            continue;
        };
        sql.push(if row == 0 { "(" } else { ", (" });
        for (at, (column, value)) in values.iter().enumerate() {
            sql.push(if at == 0 { "" } else { ", " });
            bind(sql, column, value);
        }
        sql.push(")");
    }
}
