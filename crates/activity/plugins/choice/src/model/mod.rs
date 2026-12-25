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

//! A choice as a person finds it, and who chose what.

use kampus_access::PrincipalId;
use kampus_activities::Window;
use kampus_common::{Cursor, Timestamp};
use serde::Serialize;
use uuid::Uuid;

/// What the results of a choice are for whoever reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shown {
    /// They are here.
    Shown,
    /// Learners never see them.
    Never,
    /// They come once the person has chosen.
    AfterAnswering,
    /// They come once it closes.
    AfterClosing,
    /// Too few people chose to show them without telling what each one did.
    TooFew,
}

/// The results of a choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Results {
    /// Whether they are here, or why not.
    pub shown: Shown,
    /// Whether who chose each option may be read.
    pub named: bool,
    /// How many people chose, among those the caller may count; none when they are not shown.
    pub people: Option<i64>,
    /// Whether whoever sees the results also sees who chose what, now or when they are shown.
    pub tell_names: bool,
}

/// An option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct ChoiceOption {
    /// The option.
    pub id: Uuid,
    /// What it says.
    pub text: String,
    /// How many people may choose it; none without a limit.
    pub places: Option<i64>,
    /// How many places are left; none without a limit, or when that is not told.
    pub left: Option<i64>,
    /// Whether it has no places left.
    pub full: bool,
    /// How many people chose it; none when the results are not shown.
    pub answers: Option<i64>,
}

/// A choice as a person finds it.
#[allow(clippy::struct_excessive_bools, reason = "each answers a question of its own")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Choice {
    /// Where this moment falls between the dates that apply to the person.
    pub window: Window,
    /// Its options, in their order.
    pub options: Vec<ChoiceOption>,
    /// Whether several may be chosen.
    pub several: bool,
    /// What the person chose.
    pub mine: Vec<Uuid>,
    /// When they chose it.
    pub answered_at: Option<Timestamp>,
    /// Whether somebody chose it for them.
    pub by_other: bool,
    /// Whether the person may choose now, or change what they chose.
    pub may_answer: bool,
    /// Whether they may take back what they chose.
    pub may_withdraw: bool,
    /// The results.
    pub results: Results,
    /// Whether the person looks at who chose what.
    pub reviews: bool,
    /// Whether they choose for others.
    pub manages: bool,
}

/// Somebody who chose an option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Chooser {
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
}

/// A page of those who chose an option, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Choosers {
    /// The people of the page.
    pub items: Vec<Chooser>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many there are in all.
    pub total: i64,
}

/// A person of a choice and what they chose, for whoever looks at it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Answerer {
    /// The person.
    pub account: PrincipalId,
    /// The name they show.
    pub name: String,
    /// Whether they take part in the course now.
    pub active: bool,
    /// What they chose; nothing when they did not.
    pub options: Vec<Uuid>,
    /// When they chose it.
    pub answered_at: Option<Timestamp>,
    /// Whether somebody chose it for them.
    pub by_other: bool,
}

/// A page of the people of a choice, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Answerers {
    /// The people of the page.
    pub items: Vec<Answerer>,
    /// Where the next page starts, when there are more.
    pub next: Option<Cursor>,
    /// How many people the search finds in all.
    pub total: i64,
    /// How many people are expected to choose.
    pub expected: i64,
    /// Of those, how many did.
    pub answered: i64,
}
