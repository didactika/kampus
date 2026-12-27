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
// @package   kampus-question-true-false
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Something that is true or false.

use kampus_common::Result;
use kampus_common::text::content;
use kampus_question::kind::PlacedText;
use kampus_question::{
    Answer, Asks, Choice, Given, Graded, Marked, Mix, Part, QuestionKind, Saying, Shown, Verdict,
};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The only part of the question.
const PART: &str = "answer";

/// The key of true.
const TRUE: &str = "true";

/// The key of false.
const FALSE: &str = "false";

/// What a true or false keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// Whether it is true.
    pub right: bool,
    /// What is told to whoever says it is true, with format.
    #[serde(default)]
    #[schemars(length(max = 20_000))]
    pub feedback_true: String,
    /// What is told to whoever says it is false, with format.
    #[serde(default)]
    #[schemars(length(max = 20_000))]
    pub feedback_false: String,
}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct TrueFalse;

/// The key of what somebody says.
const fn key(says: bool) -> &'static str {
    if says { TRUE } else { FALSE }
}

impl QuestionKind for TrueFalse {
    type Definition = Definition;

    fn check(_: &mut Definition) -> Result<()> {
        Ok(())
    }

    fn texts(definition: &mut Definition) -> Vec<PlacedText<'_>> {
        vec![
            PlacedText {
                place: "feedback_true".to_owned(),
                shown: Shown::Feedback,
                html: &mut definition.feedback_true,
            },
            PlacedText {
                place: "feedback_false".to_owned(),
                shown: Shown::Feedback,
                html: &mut definition.feedback_false,
            },
        ]
    }

    fn parts(_: &Definition) -> Vec<Part> {
        let choice = |key: &str| Choice::new(key, Saying::Said(format!("{}.{key}", crate::module::NAME)));
        vec![Part {
            name: PART.to_owned(),
            asks: Asks::Choose {
                several: false,
                choices: vec![choice(TRUE), choice(FALSE)],
                mix: Mix::Never,
            },
        }]
    }

    fn right(definition: &Definition) -> Option<Answer> {
        let keys = vec![key(definition.right).to_owned()];
        Some(Answer::of(PART, Given::Chosen { keys }))
    }

    fn grade(definition: &Definition, answer: &Answer) -> Graded {
        let said = match answer.given(PART) {
            Some(Given::Chosen { keys }) => keys.first(),
            _ => None,
        };
        let Some(said) = said.map(|key| key == TRUE) else {
            return Graded {
                fraction: Some(Decimal::ZERO),
                ..Graded::default()
            };
        };
        let fraction = Decimal::from(u8::from(said == definition.right));
        let told = if said {
            &definition.feedback_true
        } else {
            &definition.feedback_false
        };
        Graded {
            fraction: Some(fraction),
            marks: vec![Marked {
                part: PART.to_owned(),
                key: Some(key(said).to_owned()),
                verdict: Verdict::of(fraction),
            }],
            feedback: Some(told)
                .filter(|t| !content::is_empty(t))
                .cloned()
                .into_iter()
                .collect(),
        }
    }
}
