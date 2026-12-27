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

//! What a multiple choice accepts, and what each way of answering is worth.

use kampus_question::play::{Arrangement, arrange, asked, graded, right};
use kampus_question::{Answer, Asks, Given, Saying, Verdict};
use kampus_question_multiple_choice::settings::questions::QUESTION_TYPES;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// The option of a number.
fn option(number: u128, text: &str, part: &str) -> Value {
    json!({ "id": Uuid::from_u128(number), "text": text, "part": part, "feedback": format!("<p>About {text}</p>") })
}

/// One option is right, and another is worth half.
fn one() -> Value {
    json!({ "options": [option(1, "<p>Madrid</p>", "1"), option(2, "<p>Lisbon</p>", "0.5"), option(3, "<p>Rome</p>", "0")] })
}

/// Three options are right, and the fourth takes away.
fn several() -> Value {
    json!({ "several": true, "options": [
        option(1, "<p>Two</p>", "0.33333"), option(2, "<p>Three</p>", "0.33333"),
        option(3, "<p>Five</p>", "0.33333"), option(4, "<p>Nine</p>", "-1"),
    ] })
}

/// The questions the rules are checked on.
pub(crate) fn questions() -> Vec<Value> {
    vec![one(), several()]
}

/// How a question mixed in reverse stands, with the keys of the attempt of the options that say something.
fn mixed(question: &Value) -> (Value, Arrangement) {
    let kept = (QUESTION_TYPES[0].check)(question.clone()).unwrap();
    let arrangement = arrange(&QUESTION_TYPES[0], &kept, true, &mut |_| 0).unwrap();
    (kept, arrangement)
}

/// The answer that takes the options that say some words.
fn taking((kept, arrangement): &(Value, Arrangement), words: &[&str]) -> Answer {
    let parts = asked(&QUESTION_TYPES[0], kept, arrangement).unwrap();
    let Asks::Choose { choices, .. } = &parts[0].asks else {
        panic!("it asks to choose");
    };
    let says = |saying: &Saying, word: &str| matches!(saying, Saying::Content(html) if html.contains(word));
    let keys = choices.iter().filter(|c| words.iter().any(|w| says(&c.says, w)));
    Answer::of(
        "answer",
        Given::Chosen {
            keys: keys.map(|c| c.key.clone()).collect(),
        },
    )
}

/// What some options are worth.
fn worth(question: &Value, words: &[&str]) -> Decimal {
    let at = mixed(question);
    let answer = taking(&at, words);
    graded(&QUESTION_TYPES[0], &at.0, &at.1, &answer)
        .unwrap()
        .fraction
        .unwrap()
}

#[test]
fn an_option_gives_its_part_of_the_mark() {
    assert_eq!(worth(&one(), &["Madrid"]), Decimal::ONE);
    assert_eq!(worth(&one(), &["Lisbon"]), Decimal::new(5, 1));
    assert_eq!(worth(&one(), &["Rome"]), Decimal::ZERO);
}

#[test]
fn several_options_add_their_parts_and_never_go_below_nothing() {
    assert_eq!(worth(&several(), &["Two", "Three", "Five"]), Decimal::ONE);
    assert_eq!(worth(&several(), &["Two"]), Decimal::new(33333, 5));
    assert_eq!(
        worth(&several(), &["Two", "Three", "Five", "Nine"]),
        Decimal::ZERO
    );
}

#[test]
fn what_a_learner_receives_tells_neither_the_parts_nor_the_order_written() {
    let at = mixed(&several());
    let parts = asked(&QUESTION_TYPES[0], &at.0, &at.1).unwrap();
    let sent = serde_json::to_string(&parts).unwrap();
    for secret in ["0.333", "part\"", "About", "mix", &Uuid::from_u128(1).to_string()] {
        assert!(!sent.contains(secret), "{secret} in {sent}");
    }
    assert!(sent.find("Two") > sent.find("Three"), "they are mixed: {sent}");
}

#[test]
fn it_tells_how_each_option_taken_stands_and_nothing_of_the_others() {
    let at = mixed(&several());
    let answer = taking(&at, &["Two", "Nine"]);
    let told = graded(&QUESTION_TYPES[0], &at.0, &at.1, &answer).unwrap();
    let Some(Given::Chosen { keys }) = answer.given("answer") else {
        panic!("it chose");
    };
    assert_eq!(told.marks.len(), 2);
    assert!(
        told.marks
            .iter()
            .all(|m| m.key.as_ref().is_some_and(|k| keys.contains(k)))
    );
    assert_eq!(
        told.marks.iter().filter(|m| m.verdict == Verdict::Right).count(),
        1
    );
    assert_eq!(told.feedback.len(), 2);
    let right = right(&QUESTION_TYPES[0], &at.0, &at.1).unwrap().unwrap();
    assert_eq!(right, taking(&at, &["Two", "Three", "Five"]));
}

#[test]
fn a_question_without_a_whole_mark_or_with_an_empty_option_is_refused() {
    let half = json!({ "options": [option(1, "<p>A</p>", "0.5"), option(2, "<p>B</p>", "0")] });
    let empty = json!({ "options": [option(1, "<p></p>", "1"), option(2, "<p>B</p>", "0")] });
    let alone = json!({ "options": [option(1, "<p>A</p>", "1")] });
    let twice = json!({ "options": [option(1, "<p>A</p>", "1"), option(1, "<p>B</p>", "0")] });
    let beyond = json!({ "options": [option(1, "<p>A</p>", "1"), option(2, "<p>B</p>", "-1.5")] });
    for (question, field) in [
        (half, "options"),
        (empty, "options.0.text"),
        (alone, "options"),
        (twice, "options.1.id"),
        (beyond, "options.1.part"),
    ] {
        let error = (QUESTION_TYPES[0].check)(question).unwrap_err();
        assert_eq!(error.fields()[0].field, field);
    }
}
