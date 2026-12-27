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
// @package   kampus-module
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a plugin offers to whoever writes questions: a type of question, with what it keeps and how it is graded.
//!
//! A type never draws anything and never sees an attempt. It says what a question is made of with the parts below, each
//! with its choices as they were written, and answers and grades by the keys it gave them. The core mixes the choices,
//! gives them other keys for each attempt and puts back those of the type before it asks, so the page a learner receives
//! holds nothing that tells the answer, whatever the type.

use std::collections::BTreeMap;

use kampus_common::Result;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::SchemaOf;

/// When what a text says may be read by whoever answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shown {
    /// With the question.
    Question,
    /// With what they are told about their answer.
    Feedback,
    /// With the right answer.
    Right,
}

impl Shown {
    /// The moment as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::Feedback => "feedback",
            Self::Right => "right",
        }
    }
}

/// A text with format of a question, whose files the bank keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionText {
    /// Which of its texts it is, the same each time: `option:<id>`. At most 100 characters.
    pub place: String,
    /// When it may be read.
    pub shown: Shown,
    /// The text.
    pub html: String,
}

/// What a choice says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "as", content = "value", rename_all = "snake_case")]
#[schemars(rename = "QuestionSaying")]
pub enum Saying {
    /// A text with format, with its files.
    Content(String),
    /// Some words as they were written.
    Text(String),
    /// A text of the type, by its key, in the language of whoever reads it.
    Said(String),
}

/// One of the things a learner chooses from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "QuestionChoice")]
pub struct Choice {
    /// What names it in an answer. A type gives its own, and whoever answers receives another.
    pub key: String,
    /// What it says.
    pub says: Saying,
}

impl Choice {
    /// A choice.
    #[must_use]
    pub fn new(key: impl std::fmt::Display, says: Saying) -> Self {
        Self {
            key: key.to_string(),
            says,
        }
    }
}

/// How the choices of a part are ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mix {
    /// As they were written.
    #[default]
    Never,
    /// Mixed when whoever asks the question wants them mixed.
    WhenAsked,
    /// Always mixed, because the order written tells something.
    Always,
}

/// What a part of a question asks for. What it says is all a learner is told about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(rename = "QuestionAsks")]
pub enum Asks {
    /// To choose one, or as many as they want.
    Choose {
        /// Whether several may be chosen. How many are right is never said.
        several: bool,
        /// The choices.
        choices: Vec<Choice>,
        /// How they are ordered; not told to whoever answers.
        #[serde(skip)]
        #[schemars(skip)]
        mix: Mix,
    },
    /// To write a line of text.
    Write {
        /// The most characters it takes.
        max: u16,
    },
    /// To write a number.
    Number {
        /// The units to choose from; none when only the number counts.
        units: Vec<Choice>,
    },
    /// To give each thing one of the choices.
    Pair {
        /// The things.
        items: Vec<Choice>,
        /// What goes with them: always mixed.
        choices: Vec<Choice>,
        /// How the things are ordered; not told to whoever answers.
        #[serde(skip)]
        #[schemars(skip)]
        mix: Mix,
    },
}

/// A part of a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "QuestionPart")]
pub struct Part {
    /// Its name, unique in the question: lower-case letters, digits and `_`.
    pub name: String,
    /// What it asks for.
    pub asks: Asks,
}

/// What is answered to a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[schemars(rename = "QuestionGiven")]
pub enum Given {
    /// The choices taken.
    Chosen {
        /// Their keys.
        #[schemars(length(max = 100))]
        keys: Vec<String>,
    },
    /// A text.
    Text {
        /// What was written.
        #[schemars(length(max = 10_000))]
        text: String,
    },
    /// A number.
    Number {
        /// As it was written.
        #[schemars(length(max = 60))]
        number: String,
        /// The key of its unit.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// What each thing was given, by the keys of both.
    Paired {
        /// The key of the choice, by that of the thing.
        #[schemars(length(max = 100))]
        pairs: BTreeMap<String, String>,
    },
}

/// An answer: what was given to each part, by its name. A part nobody answered is not in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(rename = "QuestionAnswer")]
pub struct Answer(pub BTreeMap<String, Given>);

impl Answer {
    /// The answer to a question of one part.
    #[must_use]
    pub fn of(part: &str, given: Given) -> Self {
        Self(BTreeMap::from([(part.to_owned(), given)]))
    }

    /// What was given to a part.
    #[must_use]
    pub fn given(&self, part: &str) -> Option<&Given> {
        self.0.get(part)
    }
}

/// How something of an answer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "QuestionVerdict")]
pub enum Verdict {
    /// It is right.
    Right,
    /// It is worth something.
    Partly,
    /// It is wrong.
    Wrong,
}

impl Verdict {
    /// How a part of the mark stands.
    #[must_use]
    pub fn of(fraction: Decimal) -> Self {
        if fraction >= Decimal::ONE {
            Self::Right
        } else if fraction > Decimal::ZERO {
            Self::Partly
        } else {
            Self::Wrong
        }
    }
}

/// How one thing of an answer stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "QuestionMarked")]
pub struct Marked {
    /// The part it is of.
    pub part: String,
    /// The choice or the thing, by its key; the whole part without it.
    pub key: Option<String>,
    /// How it stands.
    pub verdict: Verdict,
}

/// How an answer was graded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "QuestionGraded")]
pub struct Graded {
    /// The part of the mark it is worth, from 0 to 1; none when a person grades it.
    #[schemars(with = "Option<String>")]
    pub fraction: Option<Decimal>,
    /// How each thing of what was answered stands. It tells only of what was answered: never that something else was
    /// right.
    pub marks: Vec<Marked>,
    /// What is told about what was answered, with format.
    pub feedback: Vec<String>,
}

/// A type of question, which a plugin offers. Its functions take the definition as it is kept, once
/// [`QuestionTypeDeclaration::check`] accepted it, and speak of choices by the keys the type gave them.
#[derive(Clone, Copy)]
pub struct QuestionTypeDeclaration {
    /// Its code, that of its plugin.
    pub code: &'static str,
    /// What it asks, in one sentence.
    pub summary: &'static str,
    /// The name of its icon.
    pub icon: &'static str,
    /// Whether somebody answers it, and it has a mark.
    pub asks: bool,
    /// The schema of its definition.
    pub definition: SchemaOf,
    /// Checks a definition and leaves it as it is kept. Its errors are `validation` and name the fields.
    pub check: fn(Value) -> Result<Value>,
    /// The texts with format of a definition.
    pub texts: fn(&Value) -> Result<Vec<QuestionText>>,
    /// The definition with other texts, in the order [`QuestionTypeDeclaration::texts`] gives them.
    pub with_texts: fn(Value, Vec<String>) -> Result<Value>,
    /// The parts of a question, as they were written.
    pub parts: fn(&Value) -> Result<Vec<Part>>,
    /// The right answer, or one of them; none when there is none to tell.
    pub right: fn(&Value) -> Result<Option<Answer>>,
    /// Grades an answer that fits the parts.
    pub grade: fn(&Value, &Answer) -> Result<Graded>,
}

impl std::fmt::Debug for QuestionTypeDeclaration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuestionTypeDeclaration")
            .field("code", &self.code)
            .finish_non_exhaustive()
    }
}
