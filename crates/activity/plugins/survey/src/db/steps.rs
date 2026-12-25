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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The upgrade steps of the survey: its questions, what people answered, who took part and the questions kept to be used
//! again.
//!
//! In an anonymous survey nothing here joins a response with whoever gave it: the response has no person and no moment,
//! its identifier tells neither, and who took part is kept apart. A response that waits to come in with others is marked,
//! and so is the participation of whoever has any.

use kampus_db::Step;
use kampus_db::schema::{Change, Check, Column, ColumnDefault, ForeignKey, Index, OnDelete, Table, Type};

/// The course module a row goes with.
const OF_MODULE: ForeignKey = ForeignKey {
    columns: &["course_module_id"],
    module: Some("activities"),
    table: "course_module",
    references: &["id"],
    on_delete: OnDelete::Cascade,
};

/// The person a row is of.
const OF_ACCOUNT: ForeignKey = ForeignKey {
    columns: &["account_id"],
    module: Some("identity"),
    table: "account",
    references: &["id"],
    on_delete: OnDelete::Cascade,
};

/// A row of this plugin another goes with.
const fn within(columns: &'static [&'static str], table: &'static str) -> ForeignKey {
    ForeignKey {
        columns,
        module: None,
        table,
        references: &["id"],
        on_delete: OnDelete::Cascade,
    }
}

/// The kinds of question, as stored.
pub(crate) const KINDS: &[&str] = &["section", "note", "choice", "rating", "number", "text"];

/// A row for each survey: whether it is anonymous, and which version of its questions there is.
const SURVEY: Table = Table {
    name: "survey",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("anonymous", Type::Boolean),
        Column::new("version", Type::Integer).default(ColumnDefault::Int(1)),
        Column::new("reminded_at", Type::Timestamptz).nullable(),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id"]],
    foreign_keys: &[OF_MODULE],
    ..Table::EMPTY
};

/// The questions of each survey, and what stands between them.
const QUESTION: Table = Table {
    name: "question",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("position", Type::Integer),
        Column::new("kind", Type::Varchar(16)),
        Column::new("text", Type::Text),
        Column::new("content", Type::Text),
        Column::new("required", Type::Boolean),
        Column::new("settings", Type::Json("activity_survey.question")),
        Column::new("depends_on_id", Type::Uuid).nullable(),
        Column::new("depends_option_key", Type::Uuid).nullable(),
    ],
    primary_key: &["id"],
    foreign_keys: &[OF_MODULE, within(&["depends_on_id"], "question")],
    checks: &[Check::OneOf("kind", KINDS)],
    indexes: &[Index {
        columns: &["course_module_id", "position"],
        unique: false,
    }],
    without_natural_key: Some("two questions of a survey may say the same"),
    ..Table::EMPTY
};

/// What was answered at once: with its person and its moment, or with neither in an anonymous survey, where it waits until
/// it comes in with others.
const RESPONSE: Table = Table {
    name: "response",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid).nullable(),
        Column::new("submitted_at", Type::Timestamptz).nullable(),
        Column::new("waiting", Type::Boolean).default(ColumnDefault::Bool(false)),
    ],
    primary_key: &["id"],
    foreign_keys: &[OF_MODULE, OF_ACCOUNT],
    indexes: &[Index {
        columns: &["course_module_id", "waiting"],
        unique: false,
    }],
    without_natural_key: Some("a person may answer several times, and an anonymous response is of nobody"),
    ..Table::EMPTY
};

/// What was answered to a question: a row for each option, or one with the number or the text.
const ANSWER: Table = Table {
    name: "answer",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("response_id", Type::Uuid),
        Column::new("question_id", Type::Uuid),
        Column::new("option_key", Type::Uuid).nullable(),
        Column::new("number", Type::Numeric(20, 6)).nullable(),
        Column::new("text", Type::Text).nullable(),
    ],
    primary_key: &["id"],
    unique: &[&["response_id", "question_id", "option_key"]],
    foreign_keys: &[
        within(&["response_id"], "response"),
        within(&["question_id"], "question"),
    ],
    ..Table::EMPTY
};

/// Who took part, how many times and since when, whatever they answered, and whether something of theirs waits.
const PARTICIPATION: Table = Table {
    name: "participation",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("times", Type::Integer),
        Column::new("last_at", Type::Timestamptz),
        Column::new("waiting", Type::Boolean).default(ColumnDefault::Bool(false)),
    ],
    primary_key: &["id"],
    unique: &[&["course_module_id", "account_id"]],
    foreign_keys: &[OF_MODULE, OF_ACCOUNT],
    ..Table::EMPTY
};

/// What somebody has written and not sent.
const DRAFT: Table = Table {
    name: "draft",
    columns: &[
        Column::new("course_module_id", Type::Uuid),
        Column::new("account_id", Type::Uuid),
        Column::new("answers", Type::Json("activity_survey.answers")),
        Column::new("saved_at", Type::Timestamptz),
    ],
    primary_key: &["course_module_id", "account_id"],
    foreign_keys: &[OF_MODULE, OF_ACCOUNT],
    ..Table::EMPTY
};

/// Questions kept with a name in a course, a category or a campus, which go when it goes.
const TEMPLATE: Table = Table {
    name: "template",
    columns: &[
        Column::new("id", Type::Uuid),
        Column::new("scope_id", Type::Uuid),
        Column::new("name", Type::Varchar(200)),
        Column::new("questions", Type::Json("activity_survey.questions")),
        Column::new("created_at", Type::Timestamptz),
    ],
    primary_key: &["id"],
    unique: &[&["scope_id", "name"]],
    foreign_keys: &[ForeignKey {
        columns: &["scope_id"],
        module: Some("access"),
        table: "scope",
        references: &["id"],
        on_delete: OnDelete::Cascade,
    }],
    ..Table::EMPTY
};

/// The upgrade steps of this plugin.
pub const STEPS: &[Step] = &[Step {
    sequence: 1,
    name: "questions and responses",
    revert: &[],
    action: None,
    changes: &[
        Change::CreateTable(SURVEY),
        Change::CreateTable(QUESTION),
        Change::CreateTable(RESPONSE),
        Change::CreateTable(ANSWER),
        Change::CreateTable(PARTICIPATION),
        Change::CreateTable(DRAFT),
        Change::CreateTable(TEMPLATE),
    ],
}];
