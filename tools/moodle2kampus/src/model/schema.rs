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

//! The tables of a converted plugin.

use serde::Serialize;

/// What a column holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ColumnKind {
    /// An identifier.
    Uuid,
    /// A text of at most some characters.
    Varchar {
        /// How many.
        max: u16,
    },
    /// A text.
    Text {
        /// Whether it has format: the one format of Kampus, HTML that the server cleans.
        rich: bool,
    },
    /// A whole number.
    Integer {
        /// Whether it needs 64 bits.
        big: bool,
    },
    /// An exact number.
    Decimal {
        /// Its digits.
        precision: u8,
        /// Those after the point.
        scale: u8,
    },
    /// Yes or no.
    Boolean,
    /// An instant.
    Timestamp,
    /// Bytes.
    Bytes,
}

/// The value of a row that gives none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnDefault {
    /// The instant of the database.
    Now,
    /// A boolean.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A text.
    Text(String),
}

/// What a column refers to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reference {
    /// The module of Kampus; none for a table of the plugin.
    pub module: Option<&'static str>,
    /// The table.
    pub table: String,
    /// Whether the row goes with what it refers to; otherwise it forgets it.
    pub cascade: bool,
}

/// How the value of a column of the plugin becomes that of the column, which the code that reads and writes it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// As it was.
    Same,
    /// Seconds since 1970, where zero was no instant when the column may be empty.
    Seconds,
    /// A number that was yes or no.
    Flag,
    /// A number that named a row.
    Row,
}

/// What a column that may be empty now had in the plugin when it had no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Emptied {
    /// Nothing.
    #[default]
    Null,
    /// Zero.
    Zero,
    /// Nothing or zero, and it is not known which of them now.
    Either,
}

/// A column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Column {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// What it holds, as its table said it.
    pub comment: String,
    /// Its kind.
    pub kind: ColumnKind,
    /// Whether a row may be without it.
    pub nullable: bool,
    /// The value of a row that gives none.
    pub default: Option<ColumnDefault>,
    /// What it refers to.
    pub reference: Option<Reference>,
    /// How its value was kept.
    pub origin: Origin,
    /// What it had when it had no value.
    #[serde(skip)]
    pub emptied: Emptied,
}

/// The names a column has in a plugin when it says who wrote a row, and not whose it is.
const WRITERS: &[&str] = &[
    "usermodified",
    "modifierid",
    "createdby",
    "usercreated",
    "creatorid",
];

impl Column {
    /// Whether it says who wrote a row, and not whose the row is.
    #[must_use]
    pub fn names_its_writer(&self) -> bool {
        WRITERS.contains(&self.source.as_str())
    }
}

/// A table. Its primary key is always `id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Table {
    /// Its name in the plugin.
    pub source: String,
    /// Its name.
    pub name: String,
    /// What its rows are.
    pub comment: String,
    /// Its columns.
    pub columns: Vec<Column>,
    /// The columns no two rows share.
    pub unique: Vec<Vec<String>>,
    /// The columns its rows are found by.
    pub indexes: Vec<Vec<String>>,
    /// The columns of the plugin that are left out, such as the format of a text.
    pub dropped: Vec<String>,
}

impl Table {
    /// A column by its name.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    /// A column by the name it had.
    #[must_use]
    pub fn column_from(&self, source: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.source == source)
    }
}

/// An upgrade step after the first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The version of the plugin that made the change.
    pub version: i64,
    /// What it does.
    pub name: String,
    /// The tables it adds.
    pub tables: Vec<Table>,
    /// The columns it adds, each with its table.
    pub columns: Vec<(String, Column)>,
    /// The indexes it adds, each with its table.
    pub indexes: Vec<(String, Vec<String>)>,
}
