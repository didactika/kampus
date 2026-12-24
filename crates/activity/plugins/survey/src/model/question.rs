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

//! The questions of a survey, as they are written and answered.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// What a question asks for, or what stands between questions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The start of a section: what follows is shown together, under its text.
    Section,
    /// Something to read, with format.
    Note,
    /// One of some options, or several of them.
    Choice,
    /// A step of a scale, each with its value.
    Rating,
    /// A number.
    Number,
    /// A text.
    Text,
}

impl Kind {
    /// The kind as it is stored.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Section => "section",
            Self::Note => "note",
            Self::Choice => "choice",
            Self::Rating => "rating",
            Self::Number => "number",
            Self::Text => "text",
        }
    }

    /// The kind of a stored code; a text when it is none.
    #[must_use]
    pub fn of_code(code: &str) -> Self {
        [
            Self::Section,
            Self::Note,
            Self::Choice,
            Self::Rating,
            Self::Number,
        ]
        .into_iter()
        .find(|kind| kind.code() == code)
        .unwrap_or(Self::Text)
    }

    /// Whether somebody answers it.
    #[must_use]
    pub const fn asks(self) -> bool {
        !matches!(self, Self::Section | Self::Note)
    }

    /// Whether it has options.
    #[must_use]
    pub const fn has_options(self) -> bool {
        matches!(self, Self::Choice | Self::Rating)
    }
}

/// An option of a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WrittenOption {
    /// The option.
    pub id: Uuid,
    /// What it says.
    #[schemars(length(max = 300))]
    pub text: String,
    /// What it is worth in a rating.
    #[serde(default)]
    pub value: Option<Decimal>,
}

/// What has to be answered before for something to be asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Depends {
    /// A question that comes before, with options.
    pub question: Uuid,
    /// The option to be chosen in it.
    pub option: Uuid,
}

/// A question of a survey, or what stands between them. What its kind has no use for is left as it is by default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// The question, which whoever writes it identifies.
    pub id: Uuid,
    /// What it asks for.
    pub kind: Kind,
    /// The question itself, or the title of a section.
    #[serde(default)]
    #[schemars(length(max = 1000))]
    pub text: String,
    /// What a note says, with format.
    #[serde(default)]
    pub content: String,
    /// Whether it has to be answered.
    #[serde(default)]
    pub required: bool,
    /// Whether several options may be chosen.
    #[serde(default)]
    pub several: bool,
    /// The options, in their order.
    #[serde(default)]
    #[schemars(length(max = 100))]
    pub options: Vec<WrittenOption>,
    /// The least a number may be.
    #[serde(default)]
    pub min: Option<Decimal>,
    /// The most a number may be.
    #[serde(default)]
    pub max: Option<Decimal>,
    /// Whether a text has room for several lines.
    #[serde(default)]
    pub long: bool,
    /// What has to be answered before for it to be asked; always without it.
    #[serde(default)]
    pub depends: Option<Depends>,
}

/// The questions of a survey, all of them, as they are changed and kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuestionSet {
    /// The questions, in their order.
    #[schemars(length(max = 200))]
    pub questions: Vec<Question>,
}

/// What is answered to a question: only what its kind asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    /// The question.
    pub question: Uuid,
    /// The options chosen.
    #[serde(default)]
    #[schemars(length(max = 100))]
    pub options: Vec<Uuid>,
    /// The number.
    #[serde(default)]
    pub number: Option<Decimal>,
    /// The text.
    #[serde(default)]
    #[schemars(length(max = 10_000))]
    pub text: Option<String>,
}

impl Answer {
    /// Whether nothing was answered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
            && self.number.is_none()
            && self.text.as_deref().is_none_or(|t| t.trim().is_empty())
    }
}
