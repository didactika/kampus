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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The upgrade steps of the `reports` schema: the files people asked for and the reports that are sent.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// Where a file that was asked for stands.
pub const EXPORT_STATES: &[&str] = &["pending", "completed", "failed"];

/// How often a report is sent.
pub const EVERY: &[&str] = &["week", "month"];

/// A foreign key to a table of another module, by its `id`.
const fn other(
    columns: &'static [&'static str],
    module: &'static str,
    table: &'static str,
    on_delete: OnDelete,
) -> ForeignKey {
    ForeignKey {
        columns,
        module: Some(module),
        table,
        references: &["id"],
        on_delete,
    }
}

/// The upgrade steps of this module.
pub const STEPS: &[Step] = &[FILES, SENT];

/// The files people asked for.
const FILES: Step = Step {
    sequence: 1,
    name: "the files of reports",
    revert: &[],
    action: None,
    changes: &[Change::CreateTable(Table {
        name: "export",
        columns: &[
            Column::new("id", Type::Uuid),
            Column::new("scope_id", Type::Uuid),
            Column::new("report", Type::Text),
            Column::new("requested_by", Type::Uuid),
            Column::new("choices", Type::Json("reports.choices")),
            Column::new("state", Type::Text).default(ColumnDefault::Text("pending")),
            Column::new("rows", Type::Integer).nullable(),
            Column::new("file_id", Type::Uuid).nullable(),
            Column::new("error", Type::Text).nullable(),
            Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
            Column::new("completed_at", Type::Timestamptz).nullable(),
            Column::new("expires_at", Type::Timestamptz).nullable(),
        ],
        primary_key: &["id"],
        foreign_keys: &[
            other(&["scope_id"], "access", "scope", OnDelete::Cascade),
            other(&["requested_by"], "identity", "account", OnDelete::Cascade),
            other(&["file_id"], "files", "file", OnDelete::SetNull),
        ],
        checks: &[Check::OneOf("state", EXPORT_STATES)],
        indexes: &[
            Index {
                columns: &["requested_by", "scope_id", "created_at"],
                unique: false,
            },
            Index {
                columns: &["scope_id"],
                unique: false,
            },
            Index {
                columns: &["file_id"],
                unique: false,
            },
        ],
        without_natural_key: Some("a person may take a report to a file as often as they need"),
        ..Table::EMPTY
    })],
};

/// The reports that are sent each week or month, with who receives them and the files of each time.
const SENT: Step = Step {
    sequence: 2,
    name: "the reports that are sent",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(Table {
            name: "schedule",
            columns: &[
                Column::new("id", Type::Uuid),
                Column::new("scope_id", Type::Uuid),
                Column::new("report", Type::Text),
                Column::new("owner_id", Type::Uuid),
                Column::new("choices", Type::Json("reports.choices")),
                Column::new("every", Type::Text),
                Column::new("next_at", Type::Timestamptz),
                Column::new("sending_at", Type::Timestamptz).nullable(),
                Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
            ],
            primary_key: &["id"],
            foreign_keys: &[
                other(&["scope_id"], "access", "scope", OnDelete::Cascade),
                other(&["owner_id"], "identity", "account", OnDelete::Cascade),
            ],
            checks: &[Check::OneOf("every", EVERY)],
            indexes: &[
                Index {
                    columns: &["owner_id", "scope_id"],
                    unique: false,
                },
                Index {
                    columns: &["scope_id"],
                    unique: false,
                },
                Index {
                    columns: &["next_at"],
                    unique: false,
                },
            ],
            without_natural_key: Some("a report may be sent in several ways, each to its own people"),
            ..Table::EMPTY
        }),
        Change::CreateTable(Table {
            name: "schedule_reader",
            columns: &[
                Column::new("schedule_id", Type::Uuid),
                Column::new("account_id", Type::Uuid),
            ],
            primary_key: &["schedule_id", "account_id"],
            foreign_keys: &[
                SCHEDULE,
                other(&["account_id"], "identity", "account", OnDelete::Cascade),
            ],
            indexes: &[Index {
                columns: &["account_id"],
                unique: false,
            }],
            ..Table::EMPTY
        }),
        Change::AddColumn {
            table: "export",
            column: Column::new("schedule_id", Type::Uuid).nullable(),
        },
        Change::AddColumn {
            table: "export",
            column: Column::new("sent_at", Type::Timestamptz).nullable(),
        },
        Change::AddForeignKey {
            table: "export",
            foreign_key: ForeignKey {
                on_delete: OnDelete::SetNull,
                ..SCHEDULE
            },
        },
    ],
};

/// The report that is sent a line belongs to.
const SCHEDULE: ForeignKey = ForeignKey {
    columns: &["schedule_id"],
    module: None,
    table: "schedule",
    references: &["id"],
    on_delete: OnDelete::Cascade,
};
