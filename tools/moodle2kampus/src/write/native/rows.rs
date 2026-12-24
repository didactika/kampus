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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The rows of the tables of the plugin, as its functions read them.

use super::{Crate, names};
use crate::logic::row_type;
use crate::model::{Column, ColumnKind, Model, Table};
use crate::write::text::{doc, quoted};

/// The names of the types of the rows some function reads.
pub(super) fn read(model: &Model) -> Vec<String> {
    let mut found: Vec<String> = tables(model).iter().map(|t| row_type(&t.name)).collect();
    found.sort_unstable();
    found
}

/// The tables whose rows some function reads.
fn tables(model: &Model) -> Vec<Table> {
    let mut tables = model.tables_now();
    tables.retain(|t| {
        let row = row_type(&t.name);
        model.pieces.iter().any(|p| {
            let logic = &p.logic;
            names(&logic.code, &row)
                || names(&logic.answers, &row)
                || logic.takes.iter().any(|t| names(&t.ty, &row))
        })
    });
    tables
}

/// Writes `src/db/rows.rs`, when some function reads a row.
pub(super) fn write(files: &mut Crate<'_>) {
    let tables = tables(files.model);
    if tables.is_empty() {
        return;
    }
    let mut body = String::new();
    for table in &tables {
        body.push_str(&row(table));
    }
    let mut uses = String::new();
    for (import, mark) in [
        ("use kampus_common::Timestamp;\n", "Timestamp"),
        ("use rust_decimal::Decimal;\n", "Decimal"),
        ("use sqlx::postgres::PgRow;\n", "PgRow"),
        ("use sqlx::types::time::OffsetDateTime;\n", "OffsetDateTime"),
        ("use sqlx::{FromRow, Row};\n", "FromRow"),
        ("use uuid::Uuid;\n", "Uuid"),
    ] {
        if body.contains(mark) {
            uses.push_str(import);
        }
    }
    files.rust(
        "src/db/rows.rs",
        "The rows of the tables of the plugin, as its functions read them",
        &format!("{uses}\n{}\n", body.trim_end()),
    );
}

/// The type of the rows of a table.
fn row(table: &Table) -> String {
    let named = row_type(&table.name);
    let mut fields = String::new();
    let mut read = String::new();
    for column in &table.columns {
        let about = if column.comment.is_empty() {
            format!("Its `{}`", column.name)
        } else {
            column.comment.clone()
        };
        fields.push_str(&doc(&about, 4));
        fields.push_str(&format!("    pub {}: {},\n", column.name, held(column)));
        read.push_str(&format!("{}: {},", column.name, value(column)));
    }
    let columns: Vec<&str> = table.columns.iter().map(|c| c.name.as_str()).collect();
    let flags = table
        .columns
        .iter()
        .filter(|c| c.kind == ColumnKind::Boolean && !c.nullable)
        .count();
    let about = if table.comment.is_empty() {
        format!("A row of `{}`", table.name)
    } else {
        format!("A row of `{}`: {}", table.name, table.comment)
    };
    format!(
        "{}{}#[derive(Debug, Clone, PartialEq)]\npub struct {named} {{\n{fields}}}\n\nimpl {named} {{\n    /// Its columns, as a \
         statement asks for them.\n    pub const COLUMNS: &'static str = {};\n}}\n\nimpl<'r> FromRow<'r, PgRow> for {named} {{\n    \
         fn from_row(row: &'r PgRow) -> sqlx::Result<Self> {{\n        Ok(Self {{ {read} }})\n    }}\n}}\n\n",
        doc(&about, 0),
        if flags > 3 {
            "#[allow(clippy::struct_excessive_bools, reason = \"the plugin keeps them so\")]\n"
        } else {
            ""
        },
        quoted(&columns.join(", "))
    )
}

/// The type of a column in its row.
fn held(column: &Column) -> String {
    let ty = match &column.kind {
        ColumnKind::Uuid => "Uuid",
        ColumnKind::Varchar { .. } | ColumnKind::Text { .. } => "String",
        ColumnKind::Integer { .. } => "i64",
        ColumnKind::Decimal { .. } => "Decimal",
        ColumnKind::Boolean => "bool",
        ColumnKind::Timestamp => "Timestamp",
        ColumnKind::Bytes => "Vec<u8>",
    };
    if column.nullable {
        format!("Option<{ty}>")
    } else {
        ty.to_owned()
    }
}

/// What reads a column from a row of the database.
fn value(column: &Column) -> String {
    let named = quoted(&column.name);
    match (&column.kind, column.nullable) {
        (ColumnKind::Integer { big: false }, false) => format!("i64::from(row.try_get::<i32, _>({named})?)"),
        (ColumnKind::Integer { big: false }, true) => {
            format!("row.try_get::<Option<i32>, _>({named})?.map(i64::from)")
        }
        (ColumnKind::Timestamp, false) => {
            format!("Timestamp::from_offset_date_time(row.try_get({named})?)")
        }
        (ColumnKind::Timestamp, true) => format!(
            "row.try_get::<Option<OffsetDateTime>, _>({named})?.map(Timestamp::from_offset_date_time)"
        ),
        _ => format!("row.try_get({named})?"),
    }
}
