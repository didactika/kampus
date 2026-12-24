// This file is part of activity_checklist, a plugin of Kampus.
//
// Converted from mod_checklist 2026010100 with moodle2kampus on 2026-12-24, which changed it.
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

/// The checklists of the courses.
const CHECKLIST: Table = Table {
    name: "checklist",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("course_id", Type::Uuid),
        Column::new("name", Type::Varchar(255)),
        Column::new("introduction", Type::Text).nullable(),
        Column::new("updated_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id"]],
    foreign_keys: &[
        refers(
            &["course_module_id"],
            Some("activities"),
            "course_module",
            OnDelete::Cascade,
        ),
        refers(&["course_id"], Some("courses"), "course", OnDelete::Cascade),
    ],
    indexes: &[Index {
        columns: &["course_id"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// What there is to do in each.
const ENTRY: Table = Table {
    name: "entry",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("checklist_id", Type::Uuid),
        Column::new("label", Type::Varchar(255)),
        Column::new("position", Type::Integer).default(ColumnDefault::Int(0)),
    ],
    primary_key: &["id"],
    without_natural_key: Some("the plugin it comes from gave it none"),
    foreign_keys: &[refers(&["checklist_id"], None, "checklist", OnDelete::Cascade)],
    indexes: &[Index {
        columns: &["checklist_id"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// What each person has done.
const TICK: Table = Table {
    name: "tick",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("entry_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["entry_id", "account_id"]],
    foreign_keys: &[
        refers(&["entry_id"], None, "entry", OnDelete::Cascade),
        refers(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    indexes: &[Index {
        columns: &["account_id"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "what the plugin keeps",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(CHECKLIST),
        Change::CreateTable(ENTRY),
        Change::CreateTable(TICK),
    ],
}];
