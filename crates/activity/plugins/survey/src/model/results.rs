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

//! What a survey adds up to, and what each person answered.

use kampus_access::PrincipalId;
use kampus_common::{Cursor, Timestamp};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

use super::Answer;

/// Whether the results of a survey are for whoever reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shown {
    /// They may read them.
    Shown,
    /// They are for whoever runs the course.
    Never,
    /// They come once the person has answered.
    AfterAnswering,
    /// Too few people answered to show them without telling what each one did.
    TooFew,
}

/// How many times an option was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct OptionTaken {
    /// The option.
    pub option: Uuid,
    /// In how many responses.
    pub answers: i64,
}

/// How many numbers fall between two, or how many are the same one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Range {
    /// From this one.
    pub from: Decimal,
    /// To this one, which only the last range includes; the same as the other when a number is counted by itself.
    pub to: Decimal,
    /// How many.
    pub answers: i64,
}

/// What a question adds up to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct QuestionResults {
    /// The question.
    pub question: Uuid,
    /// How many responses answered it.
    pub answers: i64,
    /// How many chose each of its options.
    pub options: Vec<OptionTaken>,
    /// The mean of its numbers, or of the values of a rating.
    pub mean: Option<Decimal>,
    /// The one in the middle.
    pub median: Option<Decimal>,
    /// The least.
    pub least: Option<Decimal>,
    /// The most.
    pub most: Option<Decimal>,
    /// How its numbers spread: one by one when few are different, otherwise by ranges.
    pub ranges: Vec<Range>,
}

/// What a survey adds up to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Results {
    /// Whether they are here, or why not.
    pub shown: Shown,
    /// How many responses they are of.
    pub responses: i64,
    /// How many more there are in an anonymous survey that wait to come in with others.
    pub waiting: i64,
    /// What each question adds up to, in their order.
    pub questions: Vec<QuestionResults>,
}

/// A text somebody wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Written {
    /// Which one it is.
    pub id: Uuid,
    /// The text.
    pub text: String,
}

/// A page of what was written to a question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Writings {
    /// The texts of the page.
    pub items: Vec<Written>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many there are in all.
    pub total: i64,
}

/// A person of a survey with a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Respondent {
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
    /// Whether they take part in the course now.
    pub active: bool,
    /// How many times they answered.
    pub times: i32,
    /// When they last did.
    pub answered_at: Option<Timestamp>,
}

/// A page of the people of a survey, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Respondents {
    /// The people of the page.
    pub items: Vec<Respondent>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many people the search finds in all.
    pub total: i64,
}

/// How many people take part in a survey.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Participation {
    /// How many are expected to answer.
    pub expected: i64,
    /// Of those, how many did.
    pub answered: i64,
    /// When those who did not were last reminded.
    pub reminded_at: Option<Timestamp>,
    /// Whether they may be reminded now.
    pub may_remind: bool,
}

/// What was answered at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Response {
    /// The response.
    pub id: Uuid,
    /// Its place among those there are, from one.
    pub number: i64,
    /// Whoever gave it; nobody in an anonymous survey.
    pub account: Option<PrincipalId>,
    /// The name they show.
    pub name: Option<String>,
    /// When; it is not known in an anonymous survey.
    pub submitted_at: Option<Timestamp>,
    /// What was answered.
    pub answers: Vec<Answer>,
}

/// A page of responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Responses {
    /// The responses of the page.
    pub items: Vec<Response>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many there are in all.
    pub total: i64,
    /// How many more there are in an anonymous survey that wait to come in with others.
    pub waiting: i64,
}
