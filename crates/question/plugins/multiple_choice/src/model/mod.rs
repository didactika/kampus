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
// @package   kampus-question-multiple-choice
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A question with some options, one or several of them right. Each option is worth a part of the mark, which may take
//! away, and has something to tell whoever takes it.

use kampus_common::text::content;
use kampus_common::{FieldError, Result};
use kampus_question::kind::PlacedText;
use kampus_question::marks::{are_whole, is_part, refuse, together};
use kampus_question::{
    Answer, Asks, Choice, Given, Graded, Marked, Mix, Part, QuestionKind, Saying, Shown, Verdict,
};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The only part of the question.
const PART: &str = "answer";

/// The fewest and the most options.
const OPTIONS: std::ops::RangeInclusive<usize> = 2..=50;

/// An option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuestionOption {
    /// The option, which whoever writes it identifies.
    pub id: Uuid,
    /// What it says, with format.
    #[schemars(length(max = 20_000))]
    pub text: String,
    /// The part of the mark it is worth, from -1 to 1.
    #[schemars(with = "String")]
    pub part: Decimal,
    /// What is told to whoever takes it, with format.
    #[serde(default)]
    #[schemars(length(max = 20_000))]
    pub feedback: String,
}

/// Whether the options are mixed unless whoever asks says otherwise.
const fn mixed() -> bool {
    true
}

/// What a multiple choice keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// Whether several options may be taken.
    #[serde(default)]
    pub several: bool,
    /// Whether the options may be mixed.
    #[serde(default = "mixed")]
    pub mix: bool,
    /// The options.
    #[schemars(length(min = 2, max = 50))]
    pub options: Vec<QuestionOption>,
}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct MultipleChoice;

/// The options an answer takes.
fn taken<'d>(definition: &'d Definition, answer: &Answer) -> Vec<&'d QuestionOption> {
    let Some(Given::Chosen { keys }) = answer.given(PART) else {
        return Vec::new();
    };
    definition
        .options
        .iter()
        .filter(|o| keys.contains(&o.id.to_string()))
        .collect()
}

impl QuestionKind for MultipleChoice {
    type Definition = Definition;

    fn check(definition: &mut Definition) -> Result<()> {
        let options = &definition.options;
        let mut wrong = Vec::new();
        if !OPTIONS.contains(&options.len()) {
            wrong.push(FieldError::new("options", "count"));
        }
        for (at, option) in options.iter().enumerate() {
            if options[..at].iter().any(|o| o.id == option.id) {
                wrong.push(FieldError::new(format!("options.{at}.id"), "repeated"));
            }
            if content::is_empty(&option.text) {
                wrong.push(FieldError::new(format!("options.{at}.text"), "required"));
            }
            if !is_part(option.part) {
                wrong.push(FieldError::new(format!("options.{at}.part"), "part"));
            }
        }
        let whole = if definition.several {
            are_whole(options.iter().map(|o| o.part))
        } else {
            options.iter().any(|o| o.part == Decimal::ONE)
        };
        if !whole {
            wrong.push(FieldError::new("options", "whole"));
        }
        refuse(wrong)
    }

    fn texts(definition: &mut Definition) -> Vec<PlacedText<'_>> {
        definition
            .options
            .iter_mut()
            .flat_map(|option| {
                [
                    PlacedText {
                        place: format!("option:{}", option.id),
                        shown: Shown::Question,
                        html: &mut option.text,
                    },
                    PlacedText {
                        place: format!("option_feedback:{}", option.id),
                        shown: Shown::Feedback,
                        html: &mut option.feedback,
                    },
                ]
            })
            .collect()
    }

    fn parts(definition: &Definition) -> Vec<Part> {
        let choices = definition.options.iter();
        vec![Part {
            name: PART.to_owned(),
            asks: Asks::Choose {
                several: definition.several,
                choices: choices
                    .map(|o| Choice::new(o.id, Saying::Content(o.text.clone())))
                    .collect(),
                mix: if definition.mix {
                    Mix::WhenAsked
                } else {
                    Mix::Never
                },
            },
        }]
    }

    fn right(definition: &Definition) -> Option<Answer> {
        let least = if definition.several {
            Decimal::ZERO
        } else {
            Decimal::ONE
        };
        let right = definition.options.iter().filter(|o| {
            if definition.several {
                o.part > least
            } else {
                o.part >= least
            }
        });
        let keys: Vec<String> = right
            .take(if definition.several { usize::MAX } else { 1 })
            .map(|o| o.id.to_string())
            .collect();
        Some(Answer::of(PART, Given::Chosen { keys }))
    }

    fn grade(definition: &Definition, answer: &Answer) -> Graded {
        let taken = taken(definition, answer);
        let marks = taken.iter().map(|option| Marked {
            part: PART.to_owned(),
            key: Some(option.id.to_string()),
            verdict: match Verdict::of(option.part) {
                Verdict::Partly if definition.several => Verdict::Right,
                verdict => verdict,
            },
        });
        let feedback = taken.iter().filter(|o| !content::is_empty(&o.feedback));
        Graded {
            fraction: Some(together(taken.iter().map(|o| o.part))),
            marks: marks.collect(),
            feedback: feedback.map(|o| o.feedback.clone()).collect(),
        }
    }
}
