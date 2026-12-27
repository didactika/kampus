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
// @package   kampus-question-matching
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! Some things, each with what goes with it. What goes with them is always shown mixed, with others that go with none.

use std::collections::BTreeSet;

use kampus_common::text::content;
use kampus_common::{FieldError, Result};
use kampus_question::kind::PlacedText;
use kampus_question::marks::refuse;
use kampus_question::{
    Answer, Asks, Choice, Given, Graded, Marked, Mix, Part, QuestionKind, Saying, Shown, Verdict,
};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The only part of the question.
const PART: &str = "answer";

/// The fewest and the most things to match.
const PAIRS: std::ops::RangeInclusive<usize> = 2..=30;

/// The most choices that go with nothing.
const EXTRA: usize = 30;

/// The most characters of what goes with a thing.
const LONGEST: usize = 300;

/// A thing, with what goes with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    /// The thing, which whoever writes it identifies.
    pub id: Uuid,
    /// What it says, with format.
    #[schemars(length(max = 20_000))]
    pub text: String,
    /// What goes with it.
    #[schemars(length(max = 300))]
    pub answer: String,
}

/// Whether the things are mixed unless whoever asks says otherwise.
const fn mixed() -> bool {
    true
}

/// What a matching keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    /// Whether the things may be mixed; what goes with them always is.
    #[serde(default = "mixed")]
    pub mix: bool,
    /// The things, with what goes with each.
    #[schemars(length(min = 2, max = 30))]
    pub pairs: Vec<Pair>,
    /// What goes with none of them.
    #[serde(default)]
    #[schemars(length(max = 30))]
    pub extra: Vec<String>,
}

/// The type of question of this plugin.
#[derive(Debug, Clone, Copy)]
pub struct Matching;

/// What there is to choose from, once each: two things may go with the same.
fn choices(definition: &Definition) -> Vec<&str> {
    let answers = definition.pairs.iter().map(|p| p.answer.as_str());
    let all: BTreeSet<&str> = answers
        .chain(definition.extra.iter().map(String::as_str))
        .collect();
    all.into_iter().collect()
}

/// The key of a choice, by its place among them.
fn key_of(choices: &[&str], answer: &str) -> String {
    choices
        .iter()
        .position(|c| *c == answer)
        .unwrap_or_default()
        .to_string()
}

impl QuestionKind for Matching {
    type Definition = Definition;

    fn check(definition: &mut Definition) -> Result<()> {
        for pair in &mut definition.pairs {
            pair.answer = pair.answer.trim().to_owned();
        }
        definition.extra = definition.extra.iter().map(|e| e.trim().to_owned()).collect();
        definition.extra.retain(|e| !e.is_empty());
        let mut wrong = Vec::new();
        if !PAIRS.contains(&definition.pairs.len()) {
            wrong.push(FieldError::new("pairs", "count"));
        }
        for (at, pair) in definition.pairs.iter().enumerate() {
            if definition.pairs[..at].iter().any(|p| p.id == pair.id) {
                wrong.push(FieldError::new(format!("pairs.{at}.id"), "repeated"));
            }
            if content::is_empty(&pair.text) {
                wrong.push(FieldError::new(format!("pairs.{at}.text"), "required"));
            }
            if pair.answer.is_empty() || pair.answer.chars().count() > LONGEST {
                wrong.push(FieldError::new(format!("pairs.{at}.answer"), "required"));
            }
        }
        if definition.extra.len() > EXTRA {
            wrong.push(FieldError::new("extra", "count"));
        }
        for (at, extra) in definition.extra.iter().enumerate() {
            if extra.chars().count() > LONGEST {
                wrong.push(FieldError::new(format!("extra.{at}"), "length"));
            }
        }
        if choices(definition).len() < 2 {
            wrong.push(FieldError::new("extra", "alone"));
        }
        refuse(wrong)
    }

    fn texts(definition: &mut Definition) -> Vec<PlacedText<'_>> {
        let pairs = definition.pairs.iter_mut().map(|pair| PlacedText {
            place: format!("pair:{}", pair.id),
            shown: Shown::Question,
            html: &mut pair.text,
        });
        pairs.collect()
    }

    fn parts(definition: &Definition) -> Vec<Part> {
        let choices = choices(definition).into_iter().enumerate();
        let items = definition.pairs.iter();
        vec![Part {
            name: PART.to_owned(),
            asks: Asks::Pair {
                items: items
                    .map(|p| Choice::new(p.id, Saying::Content(p.text.clone())))
                    .collect(),
                choices: choices
                    .map(|(at, text)| Choice::new(at.to_string(), Saying::Text(text.to_owned())))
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
        let choices = choices(definition);
        let pairs = definition.pairs.iter();
        let pairs = pairs
            .map(|p| (p.id.to_string(), key_of(&choices, &p.answer)))
            .collect();
        Some(Answer::of(PART, Given::Paired { pairs }))
    }

    fn grade(definition: &Definition, answer: &Answer) -> Graded {
        let Some(Given::Paired { pairs }) = answer.given(PART) else {
            return Graded {
                fraction: Some(Decimal::ZERO),
                ..Graded::default()
            };
        };
        let choices = choices(definition);
        let given: Vec<(String, bool)> = definition
            .pairs
            .iter()
            .filter_map(|pair| {
                let thing = pair.id.to_string();
                let right = *pairs.get(&thing)? == key_of(&choices, &pair.answer);
                Some((thing, right))
            })
            .collect();
        let right = given.iter().filter(|(_, right)| *right).count();
        let marks = given.into_iter().map(|(thing, right)| Marked {
            part: PART.to_owned(),
            key: Some(thing),
            verdict: if right { Verdict::Right } else { Verdict::Wrong },
        });
        Graded {
            fraction: Some(Decimal::from(right) / Decimal::from(definition.pairs.len().max(1))),
            marks: marks.collect(),
            feedback: Vec::new(),
        }
    }
}
