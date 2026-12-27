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

//! What matching some of the things is worth, and what is told of what goes with them.

use kampus_question::play::{Arrangement, arrange, asked, graded, right};
use kampus_question::{Answer, Asks, Given, Saying};
use kampus_question_matching::settings::questions::QUESTION_TYPES;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// Four animals, two of which go with the same, and something that goes with none.
fn animals() -> Value {
    let pairs = [
        ("Frog", "Amphibian"),
        ("Cat", "Mammal"),
        ("Newt", "Amphibian"),
        ("Hen", "Bird"),
    ];
    let pairs = pairs.iter().zip(1u128..).map(|((text, answer), id)| {
        json!({ "id": Uuid::from_u128(id), "text": format!("<p>{text}</p>"), "answer": answer })
    });
    json!({ "mix": false, "pairs": pairs.collect::<Vec<_>>(), "extra": ["Reptile"] })
}

/// The questions the rules are checked on.
pub(crate) fn questions() -> Vec<Value> {
    vec![animals()]
}

/// The question as it is kept, with its choices turned round.
fn turned() -> (Value, Arrangement) {
    let kept = (QUESTION_TYPES[0].check)(animals()).unwrap();
    let at = arrange(&QUESTION_TYPES[0], &kept, false, &mut |_| 0).unwrap();
    (kept, at)
}

#[test]
fn what_goes_with_the_things_is_always_mixed_and_told_once_each() {
    let (kept, at) = turned();
    let parts = asked(&QUESTION_TYPES[0], &kept, &at).unwrap();
    let Asks::Pair { items, choices, .. } = &parts[0].asks else {
        panic!("it asks to match");
    };
    assert_eq!(items[0].says, Saying::Content("<p>Frog</p>".to_owned()));
    let told: Vec<&Saying> = choices.iter().map(|c| &c.says).collect();
    assert_eq!(told.len(), 4);
    assert_ne!(
        told[0],
        &Saying::Text("Amphibian".to_owned()),
        "not in alphabetical order"
    );
}

#[test]
fn each_thing_matched_is_worth_the_same() {
    let (kept, at) = turned();
    let Some(Given::Paired { mut pairs }) = right(&QUESTION_TYPES[0], &kept, &at)
        .unwrap()
        .and_then(|answer| answer.given("answer").cloned())
    else {
        panic!("it has a right answer");
    };
    assert_eq!(pairs["1"], pairs["3"], "both are amphibians");
    pairs.remove("1");
    let bird = pairs["4"].clone();
    pairs.insert("2".to_owned(), bird);
    let told = graded(
        &QUESTION_TYPES[0],
        &kept,
        &at,
        &Answer::of("answer", Given::Paired { pairs }),
    )
    .unwrap();
    assert_eq!(told.fraction, Some(Decimal::new(5, 1)));
    assert_eq!(told.marks.len(), 3, "nothing is told of what was not answered");
}

#[test]
fn things_that_all_go_with_the_same_are_refused() {
    let mut question = animals();
    question["extra"] = json!([]);
    for pair in question["pairs"].as_array_mut().unwrap() {
        pair["answer"] = json!("Animal");
    }
    let error = (QUESTION_TYPES[0].check)(question).unwrap_err();
    assert_eq!(error.fields()[0].rule, "alone");
}
