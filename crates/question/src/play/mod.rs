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
// @package   kampus-question
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
//! A question as it is asked: its choices mixed and named anew for one attempt, an answer that fits them, and how it was
//! graded. It is the only place that knows both the keys of the type and those of an attempt, so nothing that leaves it
//! towards a learner tells which choice was written first or how many are right.

use std::collections::{BTreeMap, BTreeSet};

use kampus_common::text::plain_of_rich;
use kampus_common::{Error, FieldError, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Answer, Asks, Choice, Given, Graded, Marked, Mix, Part, QuestionTypeDeclaration, Saying};

/// The decimals a part of a mark keeps.
const DECIMALS: u32 = 5;

/// How the choices of one part stand in an attempt, by the keys of the type.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Order {
    /// The things to give something to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    items: Vec<String>,
    /// The choices.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    choices: Vec<String>,
}

/// How the choices of a question stand in an attempt: decided once, when the question is given, and kept with it. It is
/// never sent to whoever answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Arrangement(BTreeMap<String, Order>);

/// Which way keys are changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Towards {
    /// From those of the type to those of the attempt.
    Attempt,
    /// From those of the attempt to those of the type.
    Type,
}

/// The key that names what stands in a place of an attempt.
fn key_at(position: usize) -> String {
    (position + 1).to_string()
}

/// A key the other way.
fn turned(order: &[String], key: &str, towards: Towards) -> Option<String> {
    match towards {
        Towards::Attempt => order.iter().position(|k| k == key).map(key_at),
        Towards::Type => {
            let at: usize = key.parse().ok()?;
            order.get(at.checked_sub(1)?).cloned()
        }
    }
}

/// An answer with its keys the other way. What names nothing is left out.
fn turn(answer: &Answer, arrangement: &Arrangement, towards: Towards) -> Answer {
    let parts = answer.0.iter().filter_map(|(name, given)| {
        let order = arrangement.0.get(name)?;
        let choice = |key: &String| turned(&order.choices, key, towards);
        let given = match given {
            Given::Chosen { keys } => Given::Chosen {
                keys: keys.iter().filter_map(choice).collect(),
            },
            Given::Text { text } => Given::Text { text: text.clone() },
            Given::Number { number, unit } => Given::Number {
                number: number.clone(),
                unit: unit.as_ref().and_then(choice),
            },
            Given::Paired { pairs } => Given::Paired {
                pairs: pairs
                    .iter()
                    .filter_map(|(item, key)| turned(&order.items, item, towards).zip(choice(key)))
                    .collect(),
            },
        };
        Some((name.clone(), given))
    });
    Answer(parts.collect())
}

/// Some choices in the order they are given, mixed or not.
fn ordered(choices: &[Choice], mixed: bool, below: &mut dyn FnMut(usize) -> usize) -> Vec<String> {
    let mut keys: Vec<String> = choices.iter().map(|c| c.key.clone()).collect();
    if mixed {
        for last in (1..keys.len()).rev() {
            keys.swap(last, below(last + 1).min(last));
        }
    }
    keys
}

/// Some choices as an attempt shows them: in its order and with its keys.
fn placed(choices: &[Choice], order: &[String]) -> Vec<Choice> {
    let by_key: BTreeMap<&str, &Choice> = choices.iter().map(|c| (c.key.as_str(), c)).collect();
    order
        .iter()
        .enumerate()
        .filter_map(|(at, key)| {
            by_key
                .get(key.as_str())
                .map(|choice| Choice::new(key_at(at), choice.says.clone()))
        })
        .collect()
}

/// A number below `limit`, each as likely as any other: what [`arrange`] mixes with.
///
/// # Panics
///
/// Never: without randomness of the system the process could not have started.
#[must_use]
pub fn random_below(limit: usize) -> usize {
    let limit = u64::try_from(limit).unwrap_or(u64::MAX).max(1);
    let fair = u64::MAX - u64::MAX % limit;
    loop {
        let drawn = getrandom::u64().unwrap_or_default();
        if drawn < fair {
            return usize::try_from(drawn % limit).unwrap_or_default();
        }
    }
}

/// Decides how the choices of a question stand in an attempt. `mixed` says whether whoever asks wants them mixed; those
/// whose order would tell something are mixed anyway. `below` draws a number below the one it is given.
///
/// # Errors
///
/// Those of a definition its type no longer reads.
pub fn arrange(
    declared: &QuestionTypeDeclaration,
    definition: &Value,
    mixed: bool,
    below: &mut dyn FnMut(usize) -> usize,
) -> Result<Arrangement> {
    let mut parts = BTreeMap::new();
    for part in (declared.parts)(definition)? {
        let wants = |mix: Mix| mix == Mix::Always || (mixed && mix == Mix::WhenAsked);
        let order = match &part.asks {
            Asks::Choose { choices, mix, .. } => Order {
                items: Vec::new(),
                choices: ordered(choices, wants(*mix), below),
            },
            Asks::Number { units } => Order {
                items: Vec::new(),
                choices: ordered(units, false, below),
            },
            Asks::Pair { items, choices, mix } => Order {
                items: ordered(items, wants(*mix), below),
                choices: ordered(choices, true, below),
            },
            Asks::Write { .. } => Order::default(),
        };
        parts.insert(part.name, order);
    }
    Ok(Arrangement(parts))
}

/// The parts of a question as an attempt shows them: all a learner is told of what it asks.
///
/// # Errors
///
/// Those of a definition its type no longer reads.
pub fn asked(
    declared: &QuestionTypeDeclaration,
    definition: &Value,
    arrangement: &Arrangement,
) -> Result<Vec<Part>> {
    let none = Order::default();
    let parts = (declared.parts)(definition)?.into_iter().map(|part| {
        let order = arrangement.0.get(&part.name).unwrap_or(&none);
        let asks = match part.asks {
            Asks::Choose { several, choices, .. } => Asks::Choose {
                several,
                choices: placed(&choices, &order.choices),
                mix: Mix::Never,
            },
            Asks::Number { units } => Asks::Number {
                units: placed(&units, &order.choices),
            },
            Asks::Pair { items, choices, .. } => Asks::Pair {
                items: placed(&items, &order.items),
                choices: placed(&choices, &order.choices),
                mix: Mix::Never,
            },
            write @ Asks::Write { .. } => write,
        };
        Part {
            name: part.name,
            asks,
        }
    });
    Ok(parts.collect())
}

/// Whether nothing was given.
fn is_nothing(given: &Given) -> bool {
    match given {
        Given::Chosen { keys } => keys.is_empty(),
        Given::Text { text } => text.trim().is_empty(),
        Given::Number { number, unit } => number.trim().is_empty() && unit.is_none(),
        Given::Paired { pairs } => pairs.is_empty(),
    }
}

/// Whether what was given fits what a part asks for.
fn fits(asks: &Asks, given: &Given) -> bool {
    let among = |choices: &[Choice], key: &String| choices.iter().any(|c| c.key == *key);
    match (asks, given) {
        (Asks::Choose { several, choices, .. }, Given::Chosen { keys }) => {
            let once: BTreeSet<&String> = keys.iter().collect();
            once.len() == keys.len()
                && (*several || keys.len() <= 1)
                && keys.iter().all(|key| among(choices, key))
        }
        (Asks::Write { max }, Given::Text { text }) => text.chars().count() <= usize::from(*max),
        (Asks::Number { units }, Given::Number { number, unit }) => {
            number.chars().count() <= 60 && unit.as_ref().is_none_or(|key| among(units, key))
        }
        (Asks::Pair { items, choices, .. }, Given::Paired { pairs }) => pairs
            .iter()
            .all(|(item, key)| among(items, item) && among(choices, key)),
        _ => false,
    }
}

/// An answer as it is kept, once it fits the parts of an attempt: without what was left empty. It never says whether it
/// is right.
///
/// # Errors
///
/// `validation` (`questions.answer_invalid`) for one that does not fit, by the names of its parts.
pub fn received(parts: &[Part], answer: Answer) -> Result<Answer> {
    let mut wrong = Vec::new();
    let mut kept = BTreeMap::new();
    for (name, given) in answer.0 {
        match parts.iter().find(|p| p.name == name) {
            Some(part) if fits(&part.asks, &given) => {
                if !is_nothing(&given) {
                    kept.insert(name, given);
                }
            }
            _ => wrong.push(FieldError::new(name, "answer")),
        }
    }
    if wrong.is_empty() {
        Ok(Answer(kept))
    } else {
        Err(Error::validation("questions.answer_invalid", wrong))
    }
}

/// Whether every part of a question has its answer, whatever it is worth.
#[must_use]
pub fn is_complete(parts: &[Part], answer: &Answer) -> bool {
    parts
        .iter()
        .all(|part| match (&part.asks, answer.given(&part.name)) {
            (Asks::Pair { items, .. }, Some(Given::Paired { pairs })) => pairs.len() == items.len(),
            (Asks::Number { units }, Some(Given::Number { number, unit })) => {
                !number.trim().is_empty() && (units.len() <= 1 || unit.is_some())
            }
            (_, Some(given)) => !is_nothing(given),
            (_, None) => false,
        })
}

/// Grades an answer of an attempt, with what it tells named by the keys of the attempt.
///
/// # Errors
///
/// Those of a definition its type no longer reads.
pub fn graded(
    declared: &QuestionTypeDeclaration,
    definition: &Value,
    arrangement: &Arrangement,
    answer: &Answer,
) -> Result<Graded> {
    let graded = (declared.grade)(definition, &turn(answer, arrangement, Towards::Type))?;
    let marks = graded.marks.into_iter().filter_map(|mark| {
        let Some(key) = &mark.key else {
            return Some(mark);
        };
        let order = arrangement.0.get(&mark.part)?;
        let keys = if order.items.is_empty() {
            &order.choices
        } else {
            &order.items
        };
        let key = turned(keys, key, Towards::Attempt)?;
        Some(Marked {
            key: Some(key),
            ..mark
        })
    });
    let mut marks: Vec<Marked> = marks.collect();
    marks.sort_by_key(|mark| {
        let at = mark.key.as_ref().and_then(|key| key.parse::<usize>().ok());
        (mark.part.clone(), at)
    });
    Ok(Graded {
        fraction: graded
            .fraction
            .map(|f| f.clamp(Decimal::ZERO, Decimal::ONE).round_dp(DECIMALS)),
        marks,
        feedback: graded.feedback,
    })
}

/// The right answer of a question, by the keys of an attempt and in the order the attempt shows them.
///
/// # Errors
///
/// Those of a definition its type no longer reads.
pub fn right(
    declared: &QuestionTypeDeclaration,
    definition: &Value,
    arrangement: &Arrangement,
) -> Result<Option<Answer>> {
    let right = (declared.right)(definition)?;
    Ok(right.map(|answer| {
        let mut answer = turn(&answer, arrangement, Towards::Attempt);
        for given in answer.0.values_mut() {
            if let Given::Chosen { keys } = given {
                keys.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
            }
        }
        answer
    }))
}

/// What a choice says, in plain text.
fn plain(says: &Saying, words: &dyn Fn(&str) -> String) -> String {
    match says {
        Saying::Content(html) => plain_of_rich(html)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        Saying::Text(text) => text.clone(),
        Saying::Said(key) => words(key),
    }
}

/// What a key says among some choices.
fn named(choices: &[Choice], key: &str, words: &dyn Fn(&str) -> String) -> String {
    choices
        .iter()
        .find(|c| c.key == key)
        .map_or_else(String::new, |c| plain(&c.says, words))
}

/// An answer in one line of plain text, for a list or a file. `words` gives the texts of the type by their key.
#[must_use]
pub fn told(parts: &[Part], answer: &Answer, words: &dyn Fn(&str) -> String) -> String {
    let told = parts.iter().filter_map(|part| {
        let said = match (&part.asks, answer.given(&part.name)?) {
            (Asks::Choose { choices, .. }, Given::Chosen { keys }) => keys
                .iter()
                .map(|key| named(choices, key, words))
                .collect::<Vec<_>>()
                .join("; "),
            (Asks::Number { units }, Given::Number { number, unit }) => {
                let unit = unit.as_ref().map(|key| named(units, key, words));
                format!("{} {}", number.trim(), unit.unwrap_or_default())
            }
            (Asks::Pair { items, choices, .. }, Given::Paired { pairs }) => items
                .iter()
                .filter_map(|item| {
                    let given = named(choices, pairs.get(&item.key)?, words);
                    Some(format!("{}: {given}", plain(&item.says, words)))
                })
                .collect::<Vec<_>>()
                .join("; "),
            (Asks::Write { .. }, Given::Text { text }) => text.clone(),
            _ => return None,
        };
        Some(said.trim().to_owned())
    });
    told.filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" | ")
}
