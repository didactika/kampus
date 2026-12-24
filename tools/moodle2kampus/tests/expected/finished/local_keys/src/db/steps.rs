// This file is part of local_keys, a plugin of Kampus.
//
// Converted from local_keys 1.0.0 (2026060100) with moodle2kampus on 2026-12-24, which changed it.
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
use kampus_db::schema::{Change, Column, ColumnDefault, Table, Type};

/// A key and the room it opens.
const KEY: Table = Table {
    name: "key",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("code", Type::Varchar(20)),
        Column::new("room", Type::Varchar(100)),
        Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["code"]],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "what the plugin keeps",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(KEY)],
}];
