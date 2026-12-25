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
// @package   kampus-activity-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The upgrade steps of the choice: its options, which follow its settings so that their places can be counted, and what
//! each person chose.

use kampus_db::Step;
use kampus_db::schema::{Change, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// The course module a row goes with.
const OF_MODULE: ForeignKey = ForeignKey {
    columns: &["course_module_id"],
    module: Some("activities"),
    table: "course_module",
    references: &["id"],
    on_delete: OnDelete::Cascade,
};

/// The options of each choice.
const OPTION: Table = Table {
    name: "option",
    columns: &[
        Column::new("course_module_id", Type::Uuid),
        Column::new("id", Type::Uuid),
        Column::new("text", Type::Text),
        Column::new("places", Type::Integer).nullable(),
    ],
    primary_key: &["course_module_id", "id"],
    foreign_keys: &[OF_MODULE],
    without_natural_key: Some("two options of a choice may say the same"),
    ..Table::EMPTY
};

/// What people chose: a row for each option of each person.
const ANSWER: Table = Table {
    name: "answer",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("option_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("by_id", Type::Uuid).nullable(),
        Column::new("answered_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id", "option_id", "account_id"]],
    foreign_keys: &[
        OF_MODULE,
        ForeignKey {
            columns: &["course_module_id", "option_id"],
            module: None,
            table: "option",
            references: &["course_module_id", "id"],
            on_delete: OnDelete::Cascade,
        },
        ForeignKey {
            columns: &["account_id"],
            module: Some("identity"),
            table: "account",
            references: &["id"],
            on_delete: OnDelete::Cascade,
        },
        ForeignKey {
            columns: &["by_id"],
            module: Some("identity"),
            table: "account",
            references: &["id"],
            on_delete: OnDelete::SetNull,
        },
    ],
    indexes: &[Index {
        columns: &["course_module_id", "account_id"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "answers",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(OPTION), Change::CreateTable(ANSWER)],
}];
