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
// @package   kampus-questions
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The upgrade steps of the question bank. A question keeps what its list shows, taken from its last version, and each
//! version keeps the whole of what it asks as one document: it is always read whole and never changed once it is ready.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// The course or the category a row goes with.
const OF_SCOPE: ForeignKey = ForeignKey {
    columns: &["scope_id"],
    module: Some("access"),
    table: "scope",
    references: &["id"],
    on_delete: OnDelete::Cascade,
};

/// A row of this module another goes with.
const fn within(columns: &'static [&'static str], table: &'static str, on_delete: OnDelete) -> ForeignKey {
    ForeignKey {
        columns,
        module: None,
        table,
        references: &["id"],
        on_delete,
    }
}

/// How a version stands, as stored.
pub(crate) const STANDINGS: &[&str] = &["draft", "ready"];

/// When a text may be read, as stored.
pub(crate) const MOMENTS: &[&str] = &["question", "feedback", "right"];

/// The folders of a bank, in a tree.
const FOLDER: Table = Table {
    name: "folder",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("scope_id", Type::Uuid),
        Column::new("parent_id", Type::Uuid).nullable(),
        Column::new("name", Type::Varchar(200)),
        Column::new("created_at", Type::Timestamptz),
    ],
    primary_key: &["id"],
    foreign_keys: &[OF_SCOPE, within(&["parent_id"], "folder", OnDelete::Cascade)],
    indexes: &[Index {
        columns: &["scope_id", "parent_id"],
        unique: false,
    }],
    without_natural_key: Some("two folders of a bank may have the same name"),
    ..Table::EMPTY
};

/// A question, with what a list shows of its last version.
const QUESTION: Table = Table {
    name: "question",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("scope_id", Type::Uuid),
        Column::new("folder_id", Type::Uuid).nullable(),
        Column::new("type_code", Type::Varchar(64)),
        Column::new("name", Type::Varchar(200)),
        Column::new("excerpt", Type::Varchar(300)),
        Column::new("search", Type::Text),
        Column::new("mark", Type::Numeric(10, 5)),
        Column::new("state", Type::Varchar(16)),
        Column::new("version", Type::Integer),
        Column::new("ready_version", Type::Integer).nullable(),
        Column::new("revision", Type::Integer).default(ColumnDefault::Int(1)),
        Column::new("retired_at", Type::Timestamptz).nullable(),
        Column::new("updated_at", Type::Timestamptz),
    ],
    primary_key: &["id"],
    foreign_keys: &[OF_SCOPE, within(&["folder_id"], "folder", OnDelete::SetNull)],
    checks: &[Check::OneOf("state", STANDINGS)],
    indexes: &[
        Index {
            columns: &["scope_id", "updated_at", "id"],
            unique: false,
        },
        Index {
            columns: &["folder_id"],
            unique: false,
        },
    ],
    without_natural_key: Some("two questions of a bank may have the same name"),
    ..Table::EMPTY
};

/// What a question asks, each time it was changed. One that is ready is never changed.
const QUESTION_VERSION: Table = Table {
    name: "question_version",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("question_id", Type::Uuid),
        Column::new("number", Type::Integer),
        Column::new("state", Type::Varchar(16)),
        Column::new("name", Type::Varchar(200)),
        Column::new("text", Type::Text),
        Column::new("mark", Type::Numeric(10, 5)),
        Column::new("feedback", Type::Text),
        Column::new("definition", Type::Json("questions.definition")),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("created_at", Type::Timestamptz),
    ],
    primary_key: &["id"],
    unique: &[&["question_id", "number"]],
    foreign_keys: &[
        within(&["question_id"], "question", OnDelete::Cascade),
        ForeignKey {
            columns: &["account_id"],
            module: Some("identity"),
            table: "account",
            references: &["id"],
            on_delete: OnDelete::SetNull,
        },
    ],
    checks: &[Check::OneOf("state", STANDINGS)],
    ..Table::EMPTY
};

/// The tags of a question, to find it and to draw from.
const QUESTION_TAG: Table = Table {
    name: "question_tag",
    columns: &[
        Column::new("question_id", Type::Uuid),
        Column::new("tag", Type::Varchar(60)),
    ],
    primary_key: &["question_id", "tag"],
    foreign_keys: &[within(&["question_id"], "question", OnDelete::Cascade)],
    indexes: &[Index {
        columns: &["tag"],
        unique: false,
    }],
    without_natural_key: Some("a question has a tag once"),
    ..Table::EMPTY
};

/// The files the texts of a version name, each with the text and when it may be read. The versions of a question share
/// them.
const VERSION_FILE: Table = Table {
    name: "version_file",
    columns: &[
        Column::new("file_id", Type::Uuid),
        Column::new("version_id", Type::Uuid),
        Column::new("place", Type::Varchar(100)),
        Column::new("shown", Type::Varchar(16)),
    ],
    primary_key: &["file_id", "version_id", "place"],
    foreign_keys: &[
        ForeignKey {
            columns: &["file_id"],
            module: Some("files"),
            table: "file",
            references: &["id"],
            on_delete: OnDelete::Cascade,
        },
        within(&["version_id"], "question_version", OnDelete::Cascade),
    ],
    checks: &[Check::OneOf("shown", MOMENTS)],
    indexes: &[Index {
        columns: &["version_id"],
        unique: false,
    }],
    without_natural_key: Some("a text names a file once"),
    ..Table::EMPTY
};

/// The activities that ask a question, which is not deleted while there is any.
const QUESTION_USE: Table = Table {
    name: "question_use",
    columns: &[
        Column::new("question_id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
    ],
    primary_key: &["question_id", "course_module_id"],
    foreign_keys: &[
        within(&["question_id"], "question", OnDelete::Cascade),
        ForeignKey {
            columns: &["course_module_id"],
            module: Some("activities"),
            table: "course_module",
            references: &["id"],
            on_delete: OnDelete::Cascade,
        },
    ],
    indexes: &[Index {
        columns: &["course_module_id"],
        unique: false,
    }],
    ..Table::EMPTY
};

/// The upgrade steps of this module.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "folders, questions and their versions",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(FOLDER),
        Change::CreateTable(QUESTION),
        Change::CreateTable(QUESTION_VERSION),
        Change::CreateTable(QUESTION_TAG),
        Change::CreateTable(VERSION_FILE),
        Change::CreateTable(QUESTION_USE),
    ],
}];
