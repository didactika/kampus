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
// @package   kampus-question-short-answer
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A few words, compared with those a teacher accepts. The first of them that fits decides what the answer is worth and
//! what is told.

mod compare;

use kampus_common::text::content;
use kampus_common::{FieldError, Result};
use kampus_question::kind::PlacedText;
use kampus_question::marks::{is_part, refuse};
use kampus_question::{Answer, Asks, Given, Graded, Marked, Part, QuestionKind, Shown, Verdict};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use compare::Compare;

/// The only part of the question.
const PART: &str = "answer";

/// The most accepted answers.
const ANSWERS: usize = 50;

/// The most characters of an answer.
const LONGEST: u16 = 500;

/// Words that are accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    /// The answer, which whoever writes it identifies.
    pub id: Uuid,
    /// The words; `*` stands for anything, and `\*` for an asterisk.
    #[schemars(length(max = 500))]
    pub text: String,
    /// The part of the mark they are worth, from 0 to 1.
    #[schemars(with = "String")]
    pub part: Decimal,
    /// What is told to whoever writes them, with format.
    #[serde(default)]
    #[schemars(length(max = 20_000))]
    pub feedback: String,
}

/// What a short answer keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// How what is written is compared.
    #[serde(default)]
    pub compare: Compare,
    /// The words that are accepted, in the order they are tried.
    #[schemars(length(min = 1, max = 50))]
    pub answers: Vec<Accepted>,
}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct ShortAnswer;

impl QuestionKind for ShortAnswer {
    type Definition = Definition;

    fn check(definition: &mut Definition) -> Result<()> {
        for answer in &mut definition.answers {
            answer.text = answer.text.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        let answers = &definition.answers;
        let mut wrong = Vec::new();
        if answers.is_empty() || answers.len() > ANSWERS {
            wrong.push(FieldError::new("answers", "count"));
        }
        for (at, answer) in answers.iter().enumerate() {
            if answers[..at].iter().any(|a| a.id == answer.id) {
                wrong.push(FieldError::new(format!("answers.{at}.id"), "repeated"));
            }
            if answer.text.is_empty() || answer.text.chars().count() > usize::from(LONGEST) {
                wrong.push(FieldError::new(format!("answers.{at}.text"), "required"));
            }
            if !is_part(answer.part) || answer.part < Decimal::ZERO {
                wrong.push(FieldError::new(format!("answers.{at}.part"), "part"));
            }
        }
        let whole = |a: &Accepted| a.part == Decimal::ONE;
        if !answers.iter().any(whole) {
            wrong.push(FieldError::new("answers", "whole"));
        } else if let Some(at) = answers.iter().position(whole) {
            let words = compare::shown(&answers[at].text);
            let first = answers
                .iter()
                .position(|a| definition.compare.fits(&a.text, &words));
            if first != Some(at) {
                wrong.push(FieldError::new(format!("answers.{at}.text"), "unreachable"));
            }
        }
        refuse(wrong)
    }

    fn texts(definition: &mut Definition) -> Vec<PlacedText<'_>> {
        let answers = definition.answers.iter_mut().map(|answer| PlacedText {
            place: format!("answer_feedback:{}", answer.id),
            shown: Shown::Feedback,
            html: &mut answer.feedback,
        });
        answers.collect()
    }

    fn parts(_: &Definition) -> Vec<Part> {
        vec![Part {
            name: PART.to_owned(),
            asks: Asks::Write { max: LONGEST },
        }]
    }

    fn right(definition: &Definition) -> Option<Answer> {
        let right = definition.answers.iter().find(|a| a.part == Decimal::ONE)?;
        let text = compare::shown(&right.text);
        Some(Answer::of(PART, Given::Text { text }))
    }

    fn grade(definition: &Definition, answer: &Answer) -> Graded {
        let Some(Given::Text { text }) = answer.given(PART) else {
            return Graded {
                fraction: Some(Decimal::ZERO),
                ..Graded::default()
            };
        };
        let accepted = definition
            .answers
            .iter()
            .find(|a| definition.compare.fits(&a.text, text));
        let fraction = accepted.map_or_default(|a| a.part);
        let feedback = accepted.filter(|a| !content::is_empty(&a.feedback));
        Graded {
            fraction: Some(fraction),
            marks: vec![Marked {
                part: PART.to_owned(),
                key: None,
                verdict: Verdict::of(fraction),
            }],
            feedback: feedback.map(|a| a.feedback.clone()).into_iter().collect(),
        }
    }
}
