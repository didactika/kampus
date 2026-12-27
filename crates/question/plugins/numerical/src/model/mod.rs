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
// @package   kampus-question-numerical
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! A number, compared with those a teacher accepts within a tolerance, and in the units they give. The first number that
//! fits decides what the answer is worth and what is told.

mod number;

use kampus_common::text::content;
use kampus_common::{FieldError, Result};
use kampus_question::kind::PlacedText;
use kampus_question::marks::{is_part, refuse};
use kampus_question::{
    Answer, Asks, Choice, Given, Graded, Marked, Part, QuestionKind, Saying, Shown, Verdict,
};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use number::read;

/// The only part of the question.
const PART: &str = "answer";

/// The most accepted numbers.
const ANSWERS: usize = 50;

/// The most units.
const UNITS: usize = 20;

/// The most characters of a unit.
const LONGEST_UNIT: usize = 50;

/// A number that is accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    /// The answer, which whoever writes it identifies.
    pub id: Uuid,
    /// The number, in the unit the others are counted in.
    #[schemars(with = "String")]
    pub number: Decimal,
    /// How far from it an answer may be, on either side.
    #[serde(default)]
    #[schemars(with = "String")]
    pub tolerance: Decimal,
    /// The part of the mark it is worth, from 0 to 1.
    #[schemars(with = "String")]
    pub part: Decimal,
    /// What is told to whoever writes it, with format.
    #[serde(default)]
    #[schemars(length(max = 20_000))]
    pub feedback: String,
}

/// A unit an answer may be written in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    /// The unit, which whoever writes it identifies.
    pub id: Uuid,
    /// Its name or its symbol.
    #[schemars(length(max = 50))]
    pub name: String,
    /// What one of it is in the unit of the accepted numbers, whose own is 1.
    #[schemars(with = "String")]
    pub factor: Decimal,
}

/// What a numerical question keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// The numbers that are accepted, in the order they are tried.
    #[schemars(length(min = 1, max = 50))]
    pub answers: Vec<Accepted>,
    /// The units to choose from; none when only the number counts, and with one it is written beside the number.
    #[serde(default)]
    #[schemars(length(max = 20))]
    pub units: Vec<Unit>,
}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct Numerical;

/// The number somebody wrote, in the unit of the accepted ones; none when it is no number or lacks its unit.
fn counted(definition: &Definition, written: &str, unit: Option<&String>) -> Option<Decimal> {
    let number = read(written)?;
    let factor = match (definition.units.as_slice(), unit) {
        ([], _) => Decimal::ONE,
        ([only], None) => only.factor,
        (units, unit) => {
            let key = unit?;
            units.iter().find(|u| u.id.to_string() == *key)?.factor
        }
    };
    number.checked_mul(factor)
}

/// Whether a number is one that is accepted.
fn fits(accepted: &Accepted, number: Decimal) -> bool {
    number
        .checked_sub(accepted.number)
        .is_some_and(|apart| apart.abs() <= accepted.tolerance)
}

impl QuestionKind for Numerical {
    type Definition = Definition;

    fn check(definition: &mut Definition) -> Result<()> {
        for unit in &mut definition.units {
            unit.name = unit.name.trim().to_owned();
        }
        let Definition { answers, units } = &*definition;
        let mut wrong = Vec::new();
        if answers.is_empty() || answers.len() > ANSWERS {
            wrong.push(FieldError::new("answers", "count"));
        }
        for (at, answer) in answers.iter().enumerate() {
            if answers[..at].iter().any(|a| a.id == answer.id) {
                wrong.push(FieldError::new(format!("answers.{at}.id"), "repeated"));
            }
            if answer.tolerance < Decimal::ZERO {
                wrong.push(FieldError::new(format!("answers.{at}.tolerance"), "negative"));
            }
            if !is_part(answer.part) || answer.part < Decimal::ZERO {
                wrong.push(FieldError::new(format!("answers.{at}.part"), "part"));
            }
        }
        match answers.iter().position(|a| a.part == Decimal::ONE) {
            None => wrong.push(FieldError::new("answers", "whole")),
            Some(at) if answers[..at].iter().any(|a| fits(a, answers[at].number)) => {
                wrong.push(FieldError::new(format!("answers.{at}.number"), "unreachable"));
            }
            Some(_) => {}
        }
        if units.len() > UNITS {
            wrong.push(FieldError::new("units", "count"));
        }
        for (at, unit) in units.iter().enumerate() {
            if units[..at].iter().any(|u| u.id == unit.id || u.name == unit.name) {
                wrong.push(FieldError::new(format!("units.{at}.name"), "repeated"));
            }
            if unit.name.is_empty() || unit.name.chars().count() > LONGEST_UNIT {
                wrong.push(FieldError::new(format!("units.{at}.name"), "required"));
            }
            if unit.factor <= Decimal::ZERO {
                wrong.push(FieldError::new(format!("units.{at}.factor"), "positive"));
            }
        }
        if !units.is_empty() && !units.iter().any(|u| u.factor == Decimal::ONE) {
            wrong.push(FieldError::new("units", "base"));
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

    fn parts(definition: &Definition) -> Vec<Part> {
        let units = definition.units.iter();
        vec![Part {
            name: PART.to_owned(),
            asks: Asks::Number {
                units: units
                    .map(|u| Choice::new(u.id, Saying::Text(u.name.clone())))
                    .collect(),
            },
        }]
    }

    fn right(definition: &Definition) -> Option<Answer> {
        let right = definition.answers.iter().find(|a| a.part == Decimal::ONE)?;
        let base = definition.units.iter().find(|u| u.factor == Decimal::ONE);
        let given = Given::Number {
            number: right.number.normalize().to_string(),
            unit: base.map(|u| u.id.to_string()),
        };
        Some(Answer::of(PART, given))
    }

    fn grade(definition: &Definition, answer: &Answer) -> Graded {
        let Some(Given::Number { number, unit }) = answer.given(PART) else {
            return Graded {
                fraction: Some(Decimal::ZERO),
                ..Graded::default()
            };
        };
        let accepted = counted(definition, number, unit.as_ref())
            .and_then(|number| definition.answers.iter().find(|a| fits(a, number)));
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
