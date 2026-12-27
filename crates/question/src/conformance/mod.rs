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
//! The rules every question plugin keeps, which its own tests and the server's run: one type of question, named as its
//! plugin, with an icon; and, on questions its tests give, parts and texts named once, a definition that stays as it is
//! kept, a right answer worth the whole mark and no answer worth none.

use std::collections::BTreeSet;

use kampus_module::Module;
use kampus_module::question::{Answer, Asks, Part, QuestionTypeDeclaration, Saying, Shown};
use rust_decimal::Decimal;
use serde_json::Value;

use crate::play;

/// The most characters of the place of a text.
const LONGEST_PLACE: usize = 100;

/// Whether a text is a name of lower-case letters, digits and `_`.
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// What is wrong with a question plugin; nothing when it keeps every rule.
#[must_use]
pub fn problems(plugin: &Module) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_name(plugin.name) || !plugin.name.starts_with(&format!("{}_", crate::TYPE)) {
        problems.push(format!("{} is not named {}_<name>", plugin.name, crate::TYPE));
    }
    let [declared] = plugin.question_types else {
        problems.push(format!(
            "{} declares one type of question, not {}",
            plugin.name,
            plugin.question_types.len()
        ));
        return problems;
    };
    if declared.code != plugin.name {
        problems.push(format!(
            "the type of {} has the code {}, not the name of its plugin",
            plugin.name, declared.code
        ));
    }
    if declared.icon.is_empty() {
        problems.push(format!("{} has no icon", declared.code));
    }
    problems
}

/// What is wrong with the names of some parts.
fn part_problems(declared: &QuestionTypeDeclaration, parts: &[Part]) -> Vec<String> {
    let mut problems = Vec::new();
    if declared.asks == parts.is_empty() {
        problems.push("says whether it asks something, and its parts say otherwise".to_owned());
    }
    let names: BTreeSet<&str> = parts.iter().map(|p| p.name.as_str()).collect();
    if names.len() != parts.len() || !names.iter().all(|name| is_name(name)) {
        problems.push("has a part with the name of another, or one that is no name".to_owned());
    }
    for part in parts {
        let lists = match &part.asks {
            Asks::Choose { choices, .. } => vec![choices],
            Asks::Number { units } => vec![units],
            Asks::Pair { items, choices, .. } => vec![items, choices],
            Asks::Write { .. } => Vec::new(),
        };
        for choices in lists {
            let keys: BTreeSet<&str> = choices.iter().map(|c| c.key.as_str()).collect();
            if keys.len() != choices.len() {
                problems.push(format!("gives two choices of {} one key", part.name));
            }
            let foreign =
                |says: &Saying| matches!(says, Saying::Said(key) if !key.starts_with(declared.code));
            if choices.iter().any(|c| foreign(&c.says)) {
                problems.push(format!("says a text of another in {}", part.name));
            }
        }
    }
    problems
}

/// What goes wrong with one question.
fn question_problems(
    declared: &QuestionTypeDeclaration,
    question: &Value,
) -> kampus_common::Result<Vec<String>> {
    let kept = (declared.check)(question.clone())?;
    let mut problems = Vec::new();
    if (declared.check)(kept.clone())? != kept {
        problems.push("changes a definition it had already checked".to_owned());
    }
    let texts = (declared.texts)(&kept)?;
    let places: BTreeSet<&str> = texts.iter().map(|t| t.place.as_str()).collect();
    if places.len() != texts.len() || places.iter().any(|p| p.is_empty() || p.len() > LONGEST_PLACE) {
        problems.push("has a text with the place of another, or a place too long".to_owned());
    }
    let same = texts.iter().map(|t| t.html.clone()).collect();
    if (declared.with_texts)(kept.clone(), same)? != kept {
        problems.push("does not leave its texts where they were".to_owned());
    }
    let parts = (declared.parts)(&kept)?;
    problems.extend(part_problems(declared, &parts));
    let asked_for: BTreeSet<&str> = texts
        .iter()
        .filter(|t| t.shown == Shown::Question)
        .map(|t| t.html.as_str())
        .collect();
    let told = parts.iter().flat_map(|part| match &part.asks {
        Asks::Choose { choices, .. } => choices.iter().collect::<Vec<_>>(),
        Asks::Pair { items, choices, .. } => items.iter().chain(choices).collect(),
        Asks::Number { units } => units.iter().collect(),
        Asks::Write { .. } => Vec::new(),
    });
    for choice in told {
        if matches!(&choice.says, Saying::Content(html) if !asked_for.contains(html.as_str())) {
            problems.push(format!(
                "shows in {} a text that is not of the question",
                choice.key
            ));
        }
    }
    if !declared.asks {
        return Ok(problems);
    }
    let arrangement = play::arrange(declared, &kept, true, &mut |below| below / 2)?;
    let asked = play::asked(declared, &kept, &arrangement)?;
    if let Some(right) = play::right(declared, &kept, &arrangement)? {
        let right = play::received(&asked, right)?;
        if !play::is_complete(&asked, &right) {
            problems.push("has a right answer that leaves something unanswered".to_owned());
        }
        if play::graded(declared, &kept, &arrangement, &right)?.fraction != Some(Decimal::ONE) {
            problems.push("does not give the whole mark to its right answer".to_owned());
        }
    }
    let nothing = play::graded(declared, &kept, &arrangement, &Answer::default())?;
    if nothing.fraction.is_some_and(|f| f != Decimal::ZERO) || !nothing.marks.is_empty() {
        problems.push("gives something to whoever answers nothing".to_owned());
    }
    Ok(problems)
}

/// What is wrong with how a type treats some questions, which its tests give; nothing when it keeps every rule.
#[must_use]
pub fn sample_problems(declared: &QuestionTypeDeclaration, questions: &[Value]) -> Vec<String> {
    let mut problems = Vec::new();
    for (at, question) in questions.iter().enumerate() {
        match question_problems(declared, question) {
            Ok(found) => problems.extend(found.into_iter().map(|p| format!("question {at} {p}"))),
            Err(error) => problems.push(format!("question {at}: {error}")),
        }
    }
    problems
}
