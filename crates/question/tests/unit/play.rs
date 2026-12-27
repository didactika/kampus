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

//! A question as an attempt asks it: mixed, named anew and answered, with a type of question made for these tests.

use std::collections::BTreeMap;

use kampus_question::play::{self, Arrangement};
use kampus_question::{
    Answer, Asks, Choice, Given, Graded, Marked, Mix, Part, QuestionTypeDeclaration, Saying, Verdict,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};

/// The parts of the question: one to choose, one to match and a number.
#[expect(clippy::unnecessary_wraps, reason = "a type may refuse its definition")]
fn parts(_: &Value) -> kampus_common::Result<Vec<Part>> {
    let choices = |keys: &[&str]| -> Vec<Choice> {
        let choice = |key: &&str| Choice::new(key, Saying::Text(format!("The {key}")));
        keys.iter().map(choice).collect()
    };
    let part = |name: &str, asks| Part {
        name: name.to_owned(),
        asks,
    };
    Ok(vec![
        part(
            "one",
            Asks::Choose {
                several: false,
                choices: choices(&["right", "wrong", "worse"]),
                mix: Mix::WhenAsked,
            },
        ),
        part(
            "pairs",
            Asks::Pair {
                items: choices(&["dog", "cow"]),
                choices: choices(&["barks", "moos"]),
                mix: Mix::Never,
            },
        ),
        part(
            "number",
            Asks::Number {
                units: choices(&["metre", "yard"]),
            },
        ),
    ])
}

/// The right answer.
fn right() -> Answer {
    Answer(BTreeMap::from([
        (
            "one".to_owned(),
            Given::Chosen {
                keys: vec!["right".to_owned()],
            },
        ),
        (
            "pairs".to_owned(),
            Given::Paired {
                pairs: [("dog", "barks"), ("cow", "moos")]
                    .map(|(item, key)| (item.to_owned(), key.to_owned()))
                    .into(),
            },
        ),
        (
            "number".to_owned(),
            Given::Number {
                number: "7".to_owned(),
                unit: Some("metre".to_owned()),
            },
        ),
    ]))
}

/// A type that is worth a third for each part, more than it should when nobody answers wrong.
const TYPE: QuestionTypeDeclaration = QuestionTypeDeclaration {
    code: "question_sample",
    summary: "A question for the tests",
    icon: "science",
    asks: true,
    definition: kampus_module::schema_of::<Value>,
    check: |value| Ok(value),
    texts: |_| Ok(Vec::new()),
    with_texts: |value, _| Ok(value),
    parts,
    right: |_| Ok(Some(right())),
    grade: |_, answer| {
        let right = right();
        let same = answer
            .0
            .iter()
            .filter(|(name, given)| right.given(name) == Some(given));
        let chosen = match answer.given("one") {
            Some(Given::Chosen { keys }) => keys.clone(),
            _ => Vec::new(),
        };
        let marks = chosen.into_iter().map(|key| Marked {
            part: "one".to_owned(),
            verdict: if key == "right" {
                Verdict::Right
            } else {
                Verdict::Wrong
            },
            key: Some(key),
        });
        Ok(Graded {
            fraction: Some(Decimal::from(same.count()) * Decimal::new(4, 1)),
            marks: marks.collect(),
            feedback: Vec::new(),
        })
    },
};

/// How the question stands with every choice the other way round, or as it was written.
fn arranged(mixed: bool) -> Arrangement {
    play::arrange(&TYPE, &json!({}), mixed, &mut |below| below / 2).unwrap()
}

/// What each choice of a part says, in its order.
fn says(part: &Part) -> Vec<String> {
    let choices = match &part.asks {
        Asks::Choose { choices, .. } | Asks::Pair { choices, .. } => choices,
        Asks::Number { units } => units,
        Asks::Write { .. } => return Vec::new(),
    };
    let said = |choice: &Choice| match &choice.says {
        Saying::Text(text) => text.clone(),
        other => format!("{other:?}"),
    };
    choices.iter().map(said).collect()
}

#[test]
fn choices_are_mixed_when_asked_and_those_that_tell_something_always() {
    let written = play::asked(&TYPE, &json!({}), &arranged(false)).unwrap();
    assert_eq!(says(&written[0]), ["The right", "The wrong", "The worse"]);
    assert_eq!(
        says(&written[1]),
        ["The barks", "The moos"].map(String::from).to_vec()
    );
    let turned = play::arrange(&TYPE, &json!({}), false, &mut |_| 0).unwrap();
    let turned = play::asked(&TYPE, &json!({}), &turned).unwrap();
    assert_eq!(says(&turned[0]), ["The right", "The wrong", "The worse"]);
    assert_eq!(says(&turned[1]), ["The moos", "The barks"]);
    assert_eq!(says(&turned[2]), ["The metre", "The yard"]);
}

#[test]
fn an_attempt_names_the_choices_by_their_place_and_tells_no_name_of_the_type() {
    let mixed = play::arrange(&TYPE, &json!({}), true, &mut |_| 0).unwrap();
    let asked = play::asked(&TYPE, &json!({}), &mixed).unwrap();
    let Asks::Choose { choices, .. } = &asked[0].asks else {
        panic!("it asks to choose");
    };
    assert_eq!(
        choices.iter().map(|c| c.key.as_str()).collect::<Vec<_>>(),
        ["1", "2", "3"]
    );
    let sent = serde_json::to_value(&asked).unwrap();
    assert!(sent[0]["asks"].get("mix").is_none());
    assert!(!sent.to_string().contains("\"right\""));
}

#[test]
fn the_right_answer_and_its_marks_come_back_by_the_names_of_the_attempt() {
    for mixed in [false, true] {
        let at = arranged(mixed);
        let asked = play::asked(&TYPE, &json!({}), &at).unwrap();
        let right = play::right(&TYPE, &json!({}), &at).unwrap().unwrap();
        assert!(play::is_complete(&asked, &right));
        let right = play::received(&asked, right).unwrap();
        let graded = play::graded(&TYPE, &json!({}), &at, &right).unwrap();
        assert_eq!(graded.fraction, Some(Decimal::ONE), "never above the whole mark");
        let Some(Given::Chosen { keys }) = right.given("one") else {
            panic!("it chose");
        };
        assert_eq!(graded.marks[0].key.as_ref(), keys.first());
        let words = play::told(&asked, &right, &|key| key.to_owned());
        assert_eq!(
            words,
            "The right | The dog: The barks; The cow: The moos | 7 The metre"
        );
    }
}

#[test]
fn an_answer_that_does_not_fit_is_refused_without_telling_whether_it_is_right() {
    let asked = play::asked(&TYPE, &json!({}), &arranged(true)).unwrap();
    let chosen = |keys: &[&str]| Given::Chosen {
        keys: keys.iter().map(|k| (*k).to_owned()).collect(),
    };
    for (part, given) in [
        ("one", chosen(&["4"])),
        ("one", chosen(&["1", "2"])),
        ("one", chosen(&["right"])),
        ("one", Given::Text { text: "1".to_owned() }),
        ("other", chosen(&["1"])),
    ] {
        let error = play::received(&asked, Answer::of(part, given)).unwrap_err();
        assert_eq!(error.code(), "questions.answer_invalid");
        assert_eq!(
            (error.fields()[0].field.as_str(), error.fields()[0].rule.as_str()),
            (part, "answer")
        );
    }
}

#[test]
fn what_was_left_empty_is_not_kept_and_a_part_without_its_answer_is_not_complete() {
    let asked = play::asked(&TYPE, &json!({}), &arranged(true)).unwrap();
    let mut answer = play::received(&asked, Answer::of("one", Given::Chosen { keys: Vec::new() })).unwrap();
    assert_eq!(answer, Answer::default());
    let half = [("1".to_owned(), "2".to_owned())];
    answer
        .0
        .insert("pairs".to_owned(), Given::Paired { pairs: half.into() });
    assert!(!play::is_complete(&asked[1..2], &answer));
}

#[test]
fn a_number_is_drawn_below_its_limit_and_every_one_comes_out() {
    let mut seen = [false; 5];
    for _ in 0..1000 {
        seen[play::random_below(5)] = true;
    }
    assert_eq!(seen, [true; 5]);
    assert_eq!(play::random_below(1), 0);
}
