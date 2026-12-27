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
// @package   kampus-question-description
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Something to read between the questions: its text is the one every question has, so it keeps nothing else.

use kampus_common::Result;
use kampus_question::kind::PlacedText;
use kampus_question::{Answer, Graded, Part, QuestionKind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a description keeps: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct Description;

impl QuestionKind for Description {
    type Definition = Definition;

    fn check(_: &mut Definition) -> Result<()> {
        Ok(())
    }

    fn texts(_: &mut Definition) -> Vec<PlacedText<'_>> {
        Vec::new()
    }

    fn parts(_: &Definition) -> Vec<Part> {
        Vec::new()
    }

    fn right(_: &Definition) -> Option<Answer> {
        None
    }

    fn grade(_: &Definition, _: &Answer) -> Graded {
        Graded::default()
    }
}
