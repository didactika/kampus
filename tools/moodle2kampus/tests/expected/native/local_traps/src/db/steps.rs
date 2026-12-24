// This file is part of local_traps, a plugin of Kampus.
//
// Converted from local_traps 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The upgrade steps of the plugin. A step that was published never changes: a change of the tables is a step after
//! the last.

use kampus_db::Step;
use kampus_db::schema::{Change, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// A foreign key to the `id` of a table; without a module, of this plugin.
const fn refers(
    columns: &'static [&'static str],
    module: Option<&'static str>,
    table: &'static str,
    on_delete: OnDelete,
) -> ForeignKey {
    ForeignKey {
        columns,
        module,
        table,
        references: &["id"],
        on_delete,
    }
}

/// A board.
const BOARD: Table = Table {
    name: "board",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("name", Type::Varchar(100)),
    ],
    primary_key: &["id"],
    without_natural_key: Some("the plugin it comes from gave it none"),
    ..Table::EMPTY
};

/// A step of a board.
const STEP: Table = Table {
    name: "step",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("board_id", Type::Uuid),
        Column::new("next_id", Type::Uuid).nullable(),
        Column::new("label", Type::Varchar(100)),
        Column::new("weight", Type::BigInt).default(ColumnDefault::Int(0)),
        Column::new("done", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("mode", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("closed_at", Type::Timestamptz).nullable(),
        Column::new("seen_at", Type::Timestamptz).nullable(),
    ],
    primary_key: &["id"],
    without_natural_key: Some("the plugin it comes from gave it none"),
    foreign_keys: &[
        refers(&["board_id"], None, "board", OnDelete::Cascade),
        refers(&["next_id"], None, "step", OnDelete::SetNull),
    ],
    indexes: &[
        Index {
            columns: &["board_id"],
            unique: false,
        },
        Index {
            columns: &["next_id"],
            unique: false,
        },
    ],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "what the plugin keeps",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(BOARD), Change::CreateTable(STEP)],
}];
