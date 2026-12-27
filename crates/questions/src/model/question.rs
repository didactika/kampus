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

//! A question of a bank, as it is listed, read, written and tried.

use kampus_access::ScopeId;
use kampus_common::Timestamp;
use kampus_question::{Answer, Graded, Part};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

kampus_common::define_id! {
    /// Identifies a question of a bank.
    pub struct QuestionId;
}

/// How a version of a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "QuestionStanding")]
pub enum Standing {
    /// Somebody is writing it: no quiz asks it, and it may still change.
    Draft,
    /// It may be asked, and never changes.
    Ready,
}

impl Standing {
    /// The standing as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Ready => "ready",
        }
    }

    /// The standing of a stored code; a draft when it is none.
    #[must_use]
    pub fn of_code(code: &str) -> Self {
        if code == Self::Ready.as_str() {
            Self::Ready
        } else {
            Self::Draft
        }
    }
}

/// How a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "QuestionState")]
pub enum State {
    /// No version of it is ready.
    Draft,
    /// It may be asked.
    Ready,
    /// It is not given to anybody new.
    Retired,
}

/// A question in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "ListedQuestion")]
pub struct Listed {
    /// The question.
    pub id: QuestionId,
    /// Its type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Its name, which learners do not see.
    pub name: String,
    /// The start of its text.
    pub excerpt: String,
    /// How it stands.
    pub state: State,
    /// Whether its last version is still being written while an earlier one may be asked.
    pub changing: bool,
    /// The number of its last version.
    pub version: i32,
    /// Its mark.
    #[schemars(with = "String")]
    pub mark: Decimal,
    /// Its folder.
    pub folder: Option<Uuid>,
    /// Its tags.
    pub tags: Vec<String>,
    /// How many activities ask it.
    pub used: i64,
    /// When it was last changed.
    pub updated_at: Timestamp,
}

/// A question, whole, with one of its versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Question {
    /// What a list shows of it.
    #[serde(flatten)]
    pub listed: Listed,
    /// The bank it is in.
    pub scope: ScopeId,
    /// The number of the version that is read.
    pub number: i32,
    /// How that version stands.
    pub standing: Standing,
    /// The text of the question, with format.
    pub text: String,
    /// What is told to everybody once they answered, with format.
    pub feedback: String,
    /// What its type keeps.
    pub definition: Value,
    /// What it was read with, for the next change.
    pub revision: i32,
    /// Whether the caller may change it.
    pub may_manage: bool,
}

/// A version of a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "QuestionVersionInfo")]
pub struct VersionInfo {
    /// Its number.
    pub number: i32,
    /// How it stands.
    pub standing: Standing,
    /// The name it had.
    pub name: String,
    /// When it was written.
    pub created_at: Timestamp,
}

/// What a question says, as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuestionFields {
    /// Its name, which learners do not see; the start of its text without it.
    #[serde(default)]
    #[schemars(length(max = 200))]
    pub name: String,
    /// The text of the question, with format.
    #[schemars(length(max = 200_000))]
    pub text: String,
    /// Its mark.
    #[schemars(with = "String")]
    pub mark: Decimal,
    /// What is told to everybody once they answered, with format.
    #[serde(default)]
    #[schemars(length(max = 200_000))]
    pub feedback: String,
    /// What its type keeps.
    pub definition: Value,
    /// Its tags.
    #[serde(default)]
    #[schemars(length(max = 20))]
    pub tags: Vec<String>,
    /// Whether it may be asked from now on; a draft otherwise.
    pub ready: bool,
}

/// A question to be added to a bank.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewQuestion {
    /// Its type.
    #[serde(rename = "type")]
    pub kind: String,
    /// The folder it goes in; none without it.
    #[serde(default)]
    pub folder: Option<Uuid>,
    /// What it says.
    pub question: QuestionFields,
}

/// Which questions of a bank are listed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct QuestionFilter {
    /// Words of its name or its text.
    #[serde(default)]
    pub search: Option<String>,
    /// Those of a folder and of the folders in it.
    #[serde(default)]
    pub folder: Option<Uuid>,
    /// Those of no folder.
    #[serde(default)]
    pub loose: bool,
    /// Those of a type.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    /// Those with a tag.
    #[serde(default)]
    pub tag: Option<String>,
    /// Those that stand so.
    #[serde(default)]
    pub state: Option<State>,
}

/// What came of copying some questions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "CopiedQuestions")]
pub struct Copied {
    /// The copies.
    pub copies: Vec<QuestionId>,
}

/// What came of deleting some questions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "DeletedQuestions")]
pub struct Deleted {
    /// How many were deleted.
    pub deleted: usize,
    /// Those that stay because an activity asks them.
    pub used: Vec<QuestionId>,
}

/// A question to be tried as a learner would see it, kept or not.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "QuestionTrial")]
pub struct Trial {
    /// Its type.
    #[serde(rename = "type")]
    pub kind: String,
    /// What its type keeps.
    pub definition: Value,
    /// What its choices are mixed with: the same one gives the same order.
    pub seed: u32,
    /// What was answered, to be graded.
    #[serde(default)]
    pub answer: Option<Answer>,
}

/// A question as a learner would see it, with what they would be told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[schemars(rename = "TriedQuestion")]
pub struct Tried {
    /// Its parts.
    pub parts: Vec<Part>,
    /// How the answer was graded, when there was one.
    pub graded: Option<Graded>,
    /// The right answer, when there was an answer and there is one to tell.
    pub right: Option<Answer>,
}
