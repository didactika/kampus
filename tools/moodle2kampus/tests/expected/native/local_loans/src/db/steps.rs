// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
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

/// What a course lends.
const ITEM: Table = Table {
    name: "item",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_id", Type::Uuid),
        Column::new("code", Type::Varchar(40)),
        Column::new("name", Type::Varchar(255)),
        Column::new("description", Type::Text).nullable(),
        Column::new("quantity", Type::BigInt).default(ColumnDefault::Int(1)),
        Column::new("price", Type::Numeric(10, 2)).nullable(),
        Column::new("visible", Type::Boolean).default(ColumnDefault::Bool(true)),
        Column::new("modified_by", Type::Uuid).nullable(),
        Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("updated_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["course_id", "code"]],
    foreign_keys: &[
        refers(&["course_id"], Some("courses"), "course", OnDelete::Cascade),
        refers(&["modified_by"], Some("identity"), "account", OnDelete::SetNull),
    ],
    indexes: &[Index {
        columns: &["modified_by"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// Who has what, and until when.
const LOAN: Table = Table {
    name: "loan",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("item_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("quantity", Type::BigInt).default(ColumnDefault::Int(1)),
        Column::new("notes", Type::Text).nullable(),
        Column::new("lent_at", Type::Timestamptz),
        Column::new("due_at", Type::Timestamptz).nullable(),
        Column::new("returned_at", Type::Timestamptz).nullable(),
    ],
    primary_key: &["id"],
    without_natural_key: Some("the plugin it comes from gave it none"),
    foreign_keys: &[
        refers(&["item_id"], None, "item", OnDelete::Cascade),
        refers(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    indexes: &[
        Index {
            columns: &["account_id", "returned_at"],
            unique: false,
        },
        Index {
            columns: &["item_id"],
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
    changes: &[Change::CreateTable(ITEM), Change::CreateTable(LOAN)],
}];
