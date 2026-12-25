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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a survey may ask and what may be answered to it, without the database: which questions make sense together, which
//! ones are asked to somebody by what they answered before, and whether each answer is one.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use kampus_common::{Error, FieldError, Result};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{Answer, Kind, Question};

/// The most questions, with what stands between them.
pub(crate) const MAX_QUESTIONS: usize = 200;

/// The most options of a question.
const MAX_OPTIONS: usize = 100;

/// The longest question.
const LONGEST: usize = 1_000;

/// The longest option.
const LONGEST_OPTION: usize = 300;

/// The longest text of a note.
const LONGEST_NOTE: usize = 20_000;

/// The longest answer in one line.
const LONGEST_LINE: usize = 500;

/// The longest answer in several.
const LONGEST_TEXT: usize = 10_000;

/// The largest number, in either direction, with room for its decimals where it is kept.
const LARGEST: i64 = 1_000_000_000;

/// Whether a number is not too large to be kept.
fn fits(number: Decimal) -> bool {
    number.abs() <= Decimal::from(LARGEST)
}

/// A text without the space around it, nor the character the database keeps in no text.
fn clean(text: &str) -> String {
    text.replace('\0', "").trim().to_owned()
}

/// Questions as they are kept: without what the kind of each has no use for, once each makes sense where it is.
///
/// # Errors
///
/// `validation` (`activity_survey.questions_invalid`) with a field for each problem, named by its question.
pub(crate) fn prepared(questions: Vec<Question>) -> Result<Vec<Question>> {
    let mut problems = Vec::new();
    if questions.len() > MAX_QUESTIONS {
        problems.push(FieldError::new("questions", "max"));
    }
    let mut before: HashMap<Uuid, BTreeSet<Uuid>> = HashMap::new();
    let mut seen = HashSet::new();
    let mut ready = Vec::with_capacity(questions.len());
    for question in questions {
        let question = plain(question);
        let mut wrong = |field: &str, rule: &str| {
            problems.push(FieldError::new(format!("{}.{field}", question.id), rule));
        };
        if !seen.insert(question.id) {
            wrong("id", "repeated");
        }
        check(&question, &mut wrong);
        if question.depends.is_some_and(|d| {
            !before
                .get(&d.question)
                .is_some_and(|options| options.contains(&d.option))
        }) {
            wrong("depends", "one_of");
        }
        if question.kind.has_options() {
            before.insert(question.id, question.options.iter().map(|o| o.id).collect());
        }
        ready.push(question);
    }
    if problems.is_empty() {
        Ok(ready)
    } else {
        Err(Error::validation("activity_survey.questions_invalid", problems))
    }
}

/// A question with nothing its kind has no use for.
fn plain(question: Question) -> Question {
    let kind = question.kind;
    let of = |wanted: Kind| kind == wanted;
    Question {
        id: question.id,
        kind,
        text: if of(Kind::Note) {
            String::new()
        } else {
            clean(&question.text)
        },
        content: if of(Kind::Note) {
            question.content
        } else {
            String::new()
        },
        required: question.required && kind.asks(),
        several: question.several && of(Kind::Choice),
        options: if kind.has_options() {
            question.options
        } else {
            Vec::new()
        }
        .into_iter()
        .map(|option| crate::WrittenOption {
            id: option.id,
            text: clean(&option.text),
            value: option.value.filter(|_| of(Kind::Rating)),
        })
        .collect(),
        min: question.min.filter(|_| of(Kind::Number)),
        max: question.max.filter(|_| of(Kind::Number)),
        long: question.long && of(Kind::Text),
        depends: question.depends,
    }
}

/// Tells what is wrong with a question by itself.
fn check(question: &Question, wrong: &mut impl FnMut(&str, &str)) {
    match question.kind {
        Kind::Note if kampus_common::text::content::is_empty(&question.content) => {
            wrong("content", "required");
        }
        Kind::Note if question.content.len() > LONGEST_NOTE => wrong("content", "max_length"),
        Kind::Note | Kind::Section => {}
        _ if question.text.is_empty() => wrong("text", "required"),
        _ => {}
    }
    if question.text.chars().count() > LONGEST {
        wrong("text", "max_length");
    }
    if question.kind.has_options() {
        if question.options.len() < 2 {
            wrong("options", "min");
        }
        if question.options.len() > MAX_OPTIONS {
            wrong("options", "max");
        }
        let ids: BTreeSet<Uuid> = question.options.iter().map(|o| o.id).collect();
        if ids.len() < question.options.len() {
            wrong("options", "repeated");
        }
        for option in &question.options {
            if option.text.is_empty() {
                wrong("options", "required");
            } else if option.text.chars().count() > LONGEST_OPTION {
                wrong("options", "max_length");
            }
            if question.kind == Kind::Rating && !option.value.is_some_and(fits) {
                wrong("options", "value");
            }
        }
    }
    for (field, number) in [("min", question.min), ("max", question.max)] {
        if number.is_some_and(|n| !fits(n)) {
            wrong(field, "range");
        }
    }
    if question.min.zip(question.max).is_some_and(|(min, max)| min > max) {
        wrong("max", "range");
    }
}

/// The questions that are asked to somebody who answers this: one that depends on an option is asked when that option was
/// chosen in a question that was asked, and what is in a section, when the section is.
pub(crate) fn asked<'q>(questions: &'q [Question], answers: &BTreeMap<Uuid, &Answer>) -> Vec<&'q Question> {
    let mut asked: Vec<&Question> = Vec::new();
    let mut chosen: HashSet<(Uuid, Uuid)> = HashSet::new();
    let mut within = true;
    for question in questions {
        let own = question
            .depends
            .is_none_or(|d| chosen.contains(&(d.question, d.option)));
        if question.kind == Kind::Section {
            within = own;
        }
        if !(own && within) {
            continue;
        }
        asked.push(question);
        if let Some(answer) = answers.get(&question.id) {
            chosen.extend(answer.options.iter().map(|option| (question.id, *option)));
        }
    }
    asked
}

/// What is kept of what somebody answers: only what they were asked and answered, each once it is an answer to its
/// question.
///
/// # Errors
///
/// `validation` (`activity_survey.answers_invalid`) with a field for each problem, named by its question.
pub(crate) fn answered(questions: &[Question], given: &[Answer]) -> Result<Vec<Answer>> {
    let mut problems = Vec::new();
    let by_question: BTreeMap<Uuid, &Answer> = given.iter().map(|a| (a.question, a)).collect();
    if by_question.len() < given.len() {
        problems.push(FieldError::new("answers", "repeated"));
    }
    let known: HashSet<Uuid> = questions.iter().filter(|q| q.kind.asks()).map(|q| q.id).collect();
    for unknown in by_question.keys().filter(|id| !known.contains(id)) {
        problems.push(FieldError::new(unknown.to_string(), "one_of"));
    }
    let mut kept = Vec::new();
    for question in asked(questions, &by_question) {
        if !question.kind.asks() {
            continue;
        }
        let given = by_question.get(&question.id).filter(|answer| !answer.is_empty());
        match given.map(|answer| read(question, answer)) {
            None if question.required => {
                problems.push(FieldError::new(question.id.to_string(), "required"));
            }
            None => {}
            Some(Ok(answer)) => kept.push(answer),
            Some(Err(rule)) => problems.push(FieldError::new(question.id.to_string(), rule)),
        }
    }
    if problems.is_empty() {
        Ok(kept)
    } else {
        Err(Error::validation("activity_survey.answers_invalid", problems))
    }
}

/// An answer as it is kept, or the rule it breaks.
fn read(question: &Question, answer: &Answer) -> std::result::Result<Answer, &'static str> {
    let blank = Answer {
        question: question.id,
        options: Vec::new(),
        number: None,
        text: None,
    };
    match question.kind {
        Kind::Section | Kind::Note => Err("one_of"),
        Kind::Choice | Kind::Rating => {
            let chosen: BTreeSet<Uuid> = answer.options.iter().copied().collect();
            let options: Vec<Uuid> = question
                .options
                .iter()
                .map(|o| o.id)
                .filter(|o| chosen.contains(o))
                .collect();
            match options.len() {
                n if n < chosen.len() => Err("one_of"),
                0 => Err("required"),
                2.. if !question.several => Err("one_of"),
                _ => Ok(Answer { options, ..blank }),
            }
        }
        Kind::Number => {
            let number = answer.number.ok_or("required")?;
            let under = question.min.is_some_and(|min| number < min);
            let over = question.max.is_some_and(|max| number > max);
            if under || over || !fits(number) {
                return Err("range");
            }
            Ok(Answer {
                number: Some(number.round_dp(6).normalize()),
                ..blank
            })
        }
        Kind::Text => {
            let text = clean(answer.text.as_deref().unwrap_or_default());
            let longest = if question.long { LONGEST_TEXT } else { LONGEST_LINE };
            if text.is_empty() {
                return Err("required");
            }
            if text.chars().count() > longest {
                return Err("max_length");
            }
            Ok(Answer {
                text: Some(text),
                ..blank
            })
        }
    }
}
