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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The upgrade steps of the forum: its discussions, their messages with their files, up to where each person has read, and
//! how much each one took part.
//!
//! The messages of a discussion are numbered one after another, so what a person has read is one number, whatever how many
//! there are; and each carries the number of the answer it hangs from, so a page of a discussion is read in its order from
//! an index.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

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

/// To the course module.
const OF_MODULE: ForeignKey = to(
    &["course_module_id"],
    Some("activities"),
    "course_module",
    OnDelete::Cascade,
);

/// A discussion: of a group or of everybody, with what its list tells, kept as each message comes. `main` is the one of a
/// forum that is one discussion, which has no first message; `of_group` stays when its group is gone, and then nobody of a
/// group reads it.
const DISCUSSION: Table = Table {
    name: "discussion",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("main", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("of_group", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("group_id", Type::Uuid).nullable(),
        Column::new("title", Type::Varchar(255)).nullable(),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("last_number", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("messages", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("private_messages", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("last_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("last_by", Type::Uuid).nullable(),
        Column::new("pinned", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("closed_at", Type::Timestamptz).nullable(),
    ],
    primary_key: &["id"],
    foreign_keys: &[
        OF_MODULE,
        to(&["group_id"], Some("courses"), "group", OnDelete::SetNull),
        to(&["account_id"], Some("identity"), "account", OnDelete::SetNull),
        to(&["last_by"], Some("identity"), "account", OnDelete::SetNull),
    ],
    checks: &[
        Check::NonNegative("last_number"),
        Check::NonNegative("messages"),
        Check::NonNegative("private_messages"),
    ],
    indexes: &[Index {
        columns: &["course_module_id", "pinned", "last_at", "id"],
        unique: false,
    }],
    without_natural_key: Some("two discussions of a forum may have the same title"),
    ..Table::EMPTY
};

/// A message, with its number in the discussion and, in `thread`, that of the answer it hangs from. One that was deleted
/// and has answers keeps its place without its text. `words` is what is searched, with neither accents nor capitals, and has
/// the title in the first message. `sent_key` is the one its sender gave it, so that sending twice
/// writes once. `edited_by` is whoever changed it last.
const MESSAGE: Table = Table {
    name: "message",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("discussion_id", Type::Uuid),
        Column::new("number", Type::Integer),
        Column::new("thread", Type::Integer),
        Column::new("parent_id", Type::Uuid).nullable(),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("body", Type::Text),
        Column::new("words", Type::Text),
        Column::new("created_at", Type::Timestamptz).default(ColumnDefault::Now),
        Column::new("edited_at", Type::Timestamptz).nullable(),
        Column::new("edited_by", Type::Uuid).nullable(),
        Column::new("deleted_at", Type::Timestamptz).nullable(),
        Column::new("private", Type::Boolean).default(ColumnDefault::Bool(false)),
        Column::new("to_account_id", Type::Uuid).nullable(),
        Column::new("sent_key", Type::Uuid).nullable(),
        Column::new("version", Type::Integer).default(ColumnDefault::Int(1)),
    ],
    primary_key: &["id"],
    unique: &[&["discussion_id", "number"], &["account_id", "sent_key"]],
    foreign_keys: &[
        to(&["discussion_id"], None, "discussion", OnDelete::Cascade),
        to(&["parent_id"], None, "message", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::SetNull),
        to(&["to_account_id"], Some("identity"), "account", OnDelete::SetNull),
        to(&["edited_by"], Some("identity"), "account", OnDelete::SetNull),
    ],
    checks: &[Check::Positive("number"), Check::Positive("thread")],
    indexes: &[
        Index {
            columns: &["discussion_id", "thread", "number"],
            unique: true,
        },
        Index {
            columns: &["account_id", "created_at"],
            unique: false,
        },
    ],
    ..Table::EMPTY
};

/// A message as it was before a change: its text, with the title when it starts a discussion, the names of its files, who
/// left it so and when.
const MESSAGE_VERSION: Table = Table {
    name: "message_version",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("message_id", Type::Uuid),
        Column::new("version", Type::Integer),
        Column::new("title", Type::Varchar(255)).nullable(),
        Column::new("body", Type::Text),
        Column::new("files", Type::TextArray),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("written_at", Type::Timestamptz),
    ],
    primary_key: &["id"],
    unique: &[&["message_id", "version"]],
    foreign_keys: &[
        to(&["message_id"], None, "message", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::SetNull),
    ],
    checks: &[Check::Positive("version")],
    ..Table::EMPTY
};

/// The files of a message.
const MESSAGE_FILE: Table = Table {
    name: "message_file",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("message_id", Type::Uuid),
        Column::new("file_id", Type::Uuid),
        Column::new("position", Type::Integer).default(ColumnDefault::Int(0)),
    ],
    primary_key: &["id"],
    unique: &[&["file_id"]],
    foreign_keys: &[
        to(&["message_id"], None, "message", OnDelete::Cascade),
        to(&["file_id"], Some("files"), "file", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// Up to which message of a discussion a person has read.
const READING: Table = Table {
    name: "reading",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("discussion_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("number", Type::Integer).default(ColumnDefault::Int(0)),
    ],
    primary_key: &["id"],
    unique: &[&["discussion_id", "account_id"]],
    foreign_keys: &[
        to(&["discussion_id"], None, "discussion", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    checks: &[Check::NonNegative("number")],
    ..Table::EMPTY
};

/// How much a person took part: the discussions they started, the answers they gave and when they last wrote.
const PARTICIPANT: Table = Table {
    name: "participant",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("discussions", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("answers", Type::Integer).default(ColumnDefault::Int(0)),
        Column::new("last_at", Type::Timestamptz).default(ColumnDefault::Now),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id", "account_id"]],
    foreign_keys: &[
        OF_MODULE,
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    checks: &[Check::NonNegative("discussions"), Check::NonNegative("answers")],
    ..Table::EMPTY
};

/// The most characters of how much somebody is told of.
const WORD: u16 = 16;

/// How much of a forum a person chose to be told of.
const FOLLOWING: Table = Table {
    name: "following",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("told", Type::Varchar(WORD)),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id", "account_id"]],
    foreign_keys: &[
        OF_MODULE,
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// Whether a person follows a discussion or does not want to hear of it; without a row, what they chose for the forum says.
const DISCUSSION_FOLLOWING: Table = Table {
    name: "discussion_following",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("discussion_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("follows", Type::Boolean),
    ],
    primary_key: &["id"],
    unique: &[&["discussion_id", "account_id"]],
    foreign_keys: &[
        to(&["discussion_id"], None, "discussion", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// What a person chose for all their forums.
const PERSON: Table = Table {
    name: "person",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("daily", Type::Boolean).default(ColumnDefault::Bool(false)),
    ],
    primary_key: &["id"],
    unique: &[&["account_id"]],
    foreign_keys: &[to(
        &["account_id"],
        Some("identity"),
        "account",
        OnDelete::Cascade,
    )],
    ..Table::EMPTY
};

/// A message that waits for the next summary of a person; it goes once it is sent.
const SUMMARY_ITEM: Table = Table {
    name: "summary_item",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("message_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
    ],
    primary_key: &["id"],
    unique: &[&["message_id", "account_id"]],
    foreign_keys: &[
        to(&["message_id"], None, "message", OnDelete::Cascade),
        to(&["account_id"], Some("identity"), "account", OnDelete::Cascade),
    ],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[FIRST, SECOND];

/// The discussions, with their messages and up to where each person has read.
const FIRST: Step = Step {
    sequence: 1,
    name: "discussions",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(DISCUSSION),
        Change::CreateTable(MESSAGE),
        Change::CreateTable(MESSAGE_VERSION),
        Change::CreateTable(MESSAGE_FILE),
        Change::CreateTable(READING),
        Change::CreateTable(PARTICIPANT),
    ],
};

/// What each person follows, and what waits for their summary of the day.
const SECOND: Step = Step {
    sequence: 2,
    name: "following",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(FOLLOWING),
        Change::CreateTable(DISCUSSION_FOLLOWING),
        Change::CreateTable(PERSON),
        Change::CreateTable(SUMMARY_ITEM),
    ],
};
