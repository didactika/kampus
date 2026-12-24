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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The upgrade steps of the assignment: the work of each person or group in each attempt, its files, its grade and what
//! happened to it.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// Where a piece of work stands.
pub const STATES: &[&str] = &["draft", "submitted", "returned"];

/// What may happen to a piece of work.
pub const HAPPENINGS: &[&str] = &["handed_in", "taken_back", "returned", "graded", "grade_removed"];

/// A foreign key to the `id` of a table.
const fn to(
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

/// The work of a person, or of a group, in an attempt.
const SUBMISSION: Table = Table {
    name: "submission",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("group_id", Type::Uuid).nullable(),
        Column::new("attempt", Type::Integer).default(ColumnDefault::Int(1)),
        Column::new("state", Type::Varchar(20)).default(ColumnDefault::Text("draft")),
        Column::new("text", Type::Text).nullable(),
        Column::new("words", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("declared_at", Type::Timestamptz).nullable(),
        Column::new("handed_in_at", Type::Timestamptz).nullable(),
        Column::new("returned_at", Type::Timestamptz).nullable(),
        Column::new("changed_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("version", Type::Integer).default(ColumnDefault::Int(1)),
    ],
    primary_key: &["id"],
    unique: &[
        &["course_module_id", "account_id", "attempt"],
        &["course_module_id", "group_id", "attempt"],
    ],
    foreign_keys: &[
        to(
            &["course_module_id"],
            Some("activities"),
            "course_module",
            OnDelete::Cascade,
        ),
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
        to(&["group_id"], Some("courses"), "group", OnDelete::Cascade),
    ],
    checks: &[
        Check::ExactlyOne(&["account_id", "group_id"]),
        Check::OneOf("state", STATES),
        Check::Positive("attempt"),
        Check::NonNegative("words"),
    ],
    ..Table::EMPTY
};

/// The files of a piece of work.
const SUBMISSION_FILE: Table = Table {
    name: "submission_file",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("submission_id", Type::Uuid),
        Column::new("file_id", Type::Uuid),
        Column::new("position", Type::Integer).default(ColumnDefault::Int(0)),
    ],
    primary_key: &["id"],
    unique: &[&["file_id"]],
    foreign_keys: &[
        to(&["submission_id"], None, "submission", OnDelete::Cascade),
        to(&["file_id"], Some("files"), "file", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// What whoever grades says of a piece of work.
const GRADE: Table = Table {
    name: "grade",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("submission_id", Type::Uuid),
        Column::new("value", Type::Numeric(10, 5)).nullable(),
        Column::new("feedback", Type::Text).nullable(),
        Column::new("graded_by", Type::Uuid).nullable(),
        Column::new("graded_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("version", Type::Integer).default(ColumnDefault::Int(1)),
    ],
    primary_key: &["id"],
    unique: &[&["submission_id"]],
    foreign_keys: &[
        to(&["submission_id"], None, "submission", OnDelete::Cascade),
        to(&["graded_by"], Some("identity"), "account", OnDelete::SetNull),
    ],
    ..Table::EMPTY
};

/// The files given back with a grade.
const FEEDBACK_FILE: Table = Table {
    name: "feedback_file",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("grade_id", Type::Uuid),
        Column::new("file_id", Type::Uuid),
        Column::new("position", Type::Integer).default(ColumnDefault::Int(0)),
    ],
    primary_key: &["id"],
    unique: &[&["file_id"]],
    foreign_keys: &[
        to(&["grade_id"], None, "grade", OnDelete::Cascade),
        to(&["file_id"], Some("files"), "file", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// What happened to a piece of work, by whom and, of a grade, what it was before.
const HISTORY: Table = Table {
    name: "history",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("submission_id", Type::Uuid),
        Column::new("what", Type::Varchar(20)),
        Column::new("by_id", Type::Uuid).nullable(),
        Column::new("happened_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("grade_before", Type::Numeric(10, 5)).nullable(),
        Column::new("grade_after", Type::Numeric(10, 5)).nullable(),
        Column::new("note", Type::Text).nullable(),
    ],
    primary_key: &["id"],
    foreign_keys: &[
        to(&["submission_id"], None, "submission", OnDelete::Cascade),
        to(&["by_id"], Some("identity"), "account", OnDelete::SetNull),
    ],
    checks: &[Check::OneOf("what", HAPPENINGS)],
    indexes: &[Index {
        columns: &["submission_id", "happened_at"],
        unique: false,
    }],
    without_natural_key: Some("the same may happen twice to a piece of work"),
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "work",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(SUBMISSION),
        Change::CreateTable(SUBMISSION_FILE),
        Change::CreateTable(GRADE),
        Change::CreateTable(FEEDBACK_FILE),
        Change::CreateTable(HISTORY),
    ],
}];
