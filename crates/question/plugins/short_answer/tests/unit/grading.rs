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

//! Which words are accepted, and what they are worth.

use kampus_question::play::{arrange, graded};
use kampus_question::{Answer, Given};
use kampus_question_short_answer::settings::questions::QUESTION_TYPES;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// A question that accepts some words, each with its part of the mark.
fn accepting(compare: &str, words: &[(&str, &str)]) -> Value {
    let answers = words.iter().zip(1u128..).map(|((text, part), id)| {
        json!({ "id": Uuid::from_u128(id), "text": text, "part": part, "feedback": format!("<p>{text}</p>") })
    });
    json!({ "compare": compare, "answers": answers.collect::<Vec<_>>() })
}

/// The questions the rules are checked on.
pub(crate) fn questions() -> Vec<Value> {
    vec![
        accepting("any_case", &[("Cervantes", "1"), ("*Cervantes*", "0.5")]),
        accepting("exactly", &[("H2O", "1")]),
        accepting("loosely", &[("*Colón", "1")]),
    ]
}

/// What some words are worth.
fn worth(question: &Value, text: &str) -> Decimal {
    let kept = (QUESTION_TYPES[0].check)(question.clone()).unwrap();
    let at = arrange(&QUESTION_TYPES[0], &kept, true, &mut |_| 0).unwrap();
    let answer = Answer::of(
        "answer",
        Given::Text {
            text: text.to_owned(),
        },
    );
    graded(&QUESTION_TYPES[0], &kept, &at, &answer)
        .unwrap()
        .fraction
        .unwrap()
}

#[test]
fn the_first_words_that_fit_decide() {
    let question = &questions()[0];
    assert_eq!(worth(question, "  cervantes "), Decimal::ONE);
    assert_eq!(
        worth(question, "Miguel de Cervantes Saavedra"),
        Decimal::new(5, 1)
    );
    assert_eq!(worth(question, "Quevedo"), Decimal::ZERO);
}

#[test]
fn capital_letters_and_accents_count_as_the_question_says() {
    assert_eq!(
        worth(&accepting("exactly", &[("Física", "1")]), "física"),
        Decimal::ZERO
    );
    assert_eq!(
        worth(&accepting("exactly", &[("Física", "1")]), "Fi\u{301}sica"),
        Decimal::ONE
    );
    assert_eq!(
        worth(&accepting("any_case", &[("Física", "1")]), "FÍSICA"),
        Decimal::ONE
    );
    assert_eq!(
        worth(&accepting("any_case", &[("Física", "1")]), "fisica"),
        Decimal::ZERO
    );
    assert_eq!(
        worth(&accepting("loosely", &[("Física", "1")]), "fisica"),
        Decimal::ONE
    );
}

#[test]
fn an_asterisk_stands_for_anything_and_may_be_written_as_one() {
    let question = accepting("any_case", &[("a*b*c", "1")]);
    for (text, fits) in [
        ("abc", true),
        ("a b b c", true),
        ("abcbc", true),
        ("ab", false),
        ("xabc", false),
    ] {
        assert_eq!(worth(&question, text) == Decimal::ONE, fits, "{text}");
    }
    let star = accepting("any_case", &[(r"2 \* 3", "1")]);
    assert_eq!(worth(&star, "2 * 3"), Decimal::ONE);
    assert_eq!(worth(&star, "2 and 3"), Decimal::ZERO);
}

#[test]
fn an_answer_no_one_could_reach_is_refused() {
    let hidden = accepting("any_case", &[("*", "0"), ("right", "1")]);
    let error = (QUESTION_TYPES[0].check)(hidden).unwrap_err();
    assert_eq!(
        (error.fields()[0].field.as_str(), error.fields()[0].rule.as_str()),
        ("answers.1.text", "unreachable")
    );
    assert!((QUESTION_TYPES[0].check)(accepting("any_case", &[("right", "0.5")])).is_err());
    assert!((QUESTION_TYPES[0].check)(accepting("any_case", &[("  ", "1")])).is_err());
}
