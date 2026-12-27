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

//! What saying true or false is worth.

use kampus_question::play::{arrange, graded, right};
use kampus_question::{Answer, Given};
use kampus_question_true_false::settings::questions::QUESTION_TYPES;
use rust_decimal::Decimal;
use serde_json::{Value, json};

/// The questions the rules are checked on.
pub(crate) fn questions() -> Vec<Value> {
    vec![
        json!({ "right": true, "feedback_true": "<p>So it is</p>" }),
        json!({ "right": false, "feedback_false": "<p>So it is not</p>" }),
    ]
}

#[test]
fn whoever_is_right_has_the_whole_mark_and_is_told_what_goes_with_it() {
    for question in questions() {
        let kept = (QUESTION_TYPES[0].check)(question).unwrap();
        let at = arrange(&QUESTION_TYPES[0], &kept, true, &mut |_| 0).unwrap();
        let answer = right(&QUESTION_TYPES[0], &kept, &at).unwrap().unwrap();
        let told = graded(&QUESTION_TYPES[0], &kept, &at, &answer).unwrap();
        assert_eq!((told.fraction, told.feedback.len()), (Some(Decimal::ONE), 1));
        let Some(Given::Chosen { keys }) = answer.given("answer") else {
            panic!("it chose");
        };
        let other = if keys[0] == "1" { "2" } else { "1" };
        let wrong = Answer::of(
            "answer",
            Given::Chosen {
                keys: vec![other.to_owned()],
            },
        );
        let told = graded(&QUESTION_TYPES[0], &kept, &at, &wrong).unwrap();
        assert_eq!((told.fraction, told.feedback.len()), (Some(Decimal::ZERO), 0));
    }
}
