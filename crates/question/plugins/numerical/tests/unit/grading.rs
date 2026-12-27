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

//! Which numbers are accepted, in which units, and how a number is read.

use kampus_question::play::{arrange, graded};
use kampus_question::{Answer, Given};
use kampus_question_numerical::model::read;
use kampus_question_numerical::settings::questions::QUESTION_TYPES;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// Gravity, better with a small tolerance than with a large one.
fn plain() -> Value {
    json!({ "answers": [
        { "id": Uuid::from_u128(1), "number": "9.81", "tolerance": "0.01", "part": "1" },
        { "id": Uuid::from_u128(2), "number": "9.81", "tolerance": "0.5", "part": "0.5", "feedback": "<p>Nearly</p>" },
    ] })
}

/// A length in metres or in centimetres.
fn length() -> Value {
    json!({
        "answers": [{ "id": Uuid::from_u128(1), "number": "2.5", "part": "1" }],
        "units": [
            { "id": Uuid::from_u128(10), "name": "m", "factor": "1" },
            { "id": Uuid::from_u128(11), "name": "cm", "factor": "0.01" },
        ],
    })
}

/// The questions the rules are checked on.
pub(crate) fn questions() -> Vec<Value> {
    vec![plain(), length()]
}

/// What a number is worth, in the unit of a key of the attempt.
fn worth(question: &Value, number: &str, unit: Option<&str>) -> Decimal {
    let kept = (QUESTION_TYPES[0].check)(question.clone()).unwrap();
    let at = arrange(&QUESTION_TYPES[0], &kept, true, &mut |_| 0).unwrap();
    let given = Given::Number {
        number: number.to_owned(),
        unit: unit.map(str::to_owned),
    };
    let told = graded(&QUESTION_TYPES[0], &kept, &at, &Answer::of("answer", given));
    told.unwrap().fraction.unwrap()
}

#[test]
fn a_number_within_the_tolerance_is_accepted() {
    for (number, part) in [
        ("9.81", "1"),
        ("9,82", "1"),
        ("9.83", "0.5"),
        ("10.32", "0"),
        ("ten", "0"),
    ] {
        assert_eq!(worth(&plain(), number, None), part.parse().unwrap(), "{number}");
    }
}

#[test]
fn a_number_counts_in_the_unit_it_is_written_in() {
    assert_eq!(worth(&length(), "2.5", Some("1")), Decimal::ONE);
    assert_eq!(worth(&length(), "250", Some("2")), Decimal::ONE);
    assert_eq!(worth(&length(), "250", Some("1")), Decimal::ZERO);
    assert_eq!(worth(&length(), "2.5", None), Decimal::ZERO);
}

#[test]
fn a_number_is_read_as_people_write_it() {
    for (written, number) in [
        ("3.14", "3.14"),
        ("3,14", "3.14"),
        ("1 000,5", "1000.5"),
        ("1.234,5", "1234.5"),
        ("1,234.5", "1234.5"),
        ("1.234.567", "1234567"),
        ("\u{2212}2", "-2"),
        (",5", "0.5"),
        ("6.02e3", "6020"),
        ("2E-2", "0.02"),
    ] {
        assert_eq!(read(written), Some(number.parse().unwrap()), "{written}");
    }
    for written in ["", "-", ".", "two", "1a", "--1", "1-2", "e5"] {
        assert_eq!(read(written), None, "{written}");
    }
}

#[test]
fn units_without_one_to_count_in_are_refused() {
    let mut question = length();
    question["units"][0]["factor"] = json!("1000");
    let error = (QUESTION_TYPES[0].check)(question).unwrap_err();
    assert_eq!(error.fields()[0].field, "units");
}
