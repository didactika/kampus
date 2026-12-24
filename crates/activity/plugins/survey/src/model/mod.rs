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

//! A survey as a person finds it, its questions, and what was answered.

mod question;
mod results;

pub use question::{Answer, Depends, Kind, Question, QuestionSet, WrittenOption};
pub use results::{
    OptionTaken, Participation, QuestionResults, Range, Respondent, Respondents, Response, Responses, Results, Shown,
    Writings, Written,
};

use kampus_access::{ScopeId, ScopeKind};
use kampus_activities::Window;
use kampus_common::Timestamp;
use serde::Serialize;
use uuid::Uuid;

/// A survey as a person finds it.
#[allow(clippy::struct_excessive_bools, reason = "each answers a question of its own")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Survey {
    /// Where this moment falls between the dates that apply to the person.
    pub window: Window,
    /// Whether nobody can tell who answered what.
    pub anonymous: bool,
    /// Whether a person may answer several times.
    pub several: bool,
    /// Whether a person may change what they answered.
    pub change: bool,
    /// The version of its questions, to change them.
    pub version: i32,
    /// Its questions, in their order; none before it opens, but for whoever prepares it or reads its results.
    pub questions: Vec<Question>,
    /// What the person has written: what they left without sending or, when they may change it, what they answered.
    pub mine: Vec<Answer>,
    /// Since when there is something of theirs that was not sent.
    pub draft_at: Option<Timestamp>,
    /// How many times they answered.
    pub times: i32,
    /// When they last did.
    pub answered_at: Option<Timestamp>,
    /// Whether they may answer now, or change what they answered.
    pub may_answer: bool,
    /// Whether they may see the results, or why not.
    pub results: Shown,
    /// Whether they read what others answered.
    pub reviews: bool,
    /// Whether they take responses away and remind those who did not answer.
    pub manages: bool,
    /// Whether they prepare its questions.
    pub edits: bool,
    /// Whether somebody answered, and so what they answered to stays as it is.
    pub answered: bool,
}

/// Questions kept to be used again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Template {
    /// The template.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Where it is kept, and so in which courses it is offered.
    pub scope: ScopeId,
    /// How many questions it has.
    pub questions: i64,
    /// Whether the person may delete it.
    pub may_delete: bool,
}

/// Where questions may be kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Place {
    /// The scope.
    pub scope: ScopeId,
    /// What it is.
    pub kind: ScopeKind,
    /// Whether the person may keep questions there.
    pub may_keep: bool,
}

/// The templates a survey may use, and where they are kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Templates {
    /// The templates, by name.
    pub items: Vec<Template>,
    /// The course of the survey and what is above it, the nearest first.
    pub places: Vec<Place>,
}
