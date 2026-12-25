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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What an assignment asks for, read from its settings, and whether somebody may change their work at a moment.

use std::collections::BTreeMap;

use kampus_activities::{Values, Window};
use kampus_common::{FieldError, Timestamp};
use rust_decimal::Decimal;
use serde_json::Value;

use crate::settings::activities::{
    DECLARATION, DECLARATION_TEXT, DRAFTS, FILE_KINDS, HAND_IN, MAX_FILE_MB, MAX_FILES, MAX_GRADE, MAX_WORDS,
    PASS_GRADE,
};
use crate::{Closed, Rules, State};

/// The most characters of the end of the name of a file.
const MAX_KIND: usize = 10;

/// The settings of a course module, by key.
type Settings = BTreeMap<String, Value>;

/// A setting that is a text, without what is around it.
fn text<'s>(settings: &'s Settings, key: &str) -> &'s str {
    settings
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
}

/// A setting that is a whole number.
fn whole(settings: &Settings, key: &str) -> i64 {
    settings.get(key).and_then(Value::as_i64).unwrap_or_default()
}

/// A setting that is on or off.
fn on(settings: &Settings, key: &str) -> bool {
    settings.get(key).and_then(Value::as_bool).unwrap_or_default()
}

/// A setting that is a number, none when it is 0.
fn number(settings: &Settings, key: &str) -> Option<Decimal> {
    let number: Decimal = settings.get(key)?.as_number()?.to_string().parse().ok()?;
    (number > Decimal::ZERO).then_some(number)
}

/// The ends of names written in a setting, such as `.pdf, docx`, and whether every one may be one.
#[must_use]
pub fn kinds(written: &str) -> (Vec<String>, bool) {
    let mut kinds: Vec<String> = Vec::new();
    let mut fine = true;
    for kind in written.split([',', ';', ' ', '\n', '\t']) {
        let kind = kind.trim().trim_start_matches(['*', '.']).to_lowercase();
        if kind.is_empty() {
            continue;
        }
        fine &= kind.chars().count() <= MAX_KIND && kind.chars().all(char::is_alphanumeric);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    (kinds, fine)
}

/// Whether the name of a file ends as one of some kinds; any does without them.
#[must_use]
pub fn is_of(name: &str, kinds: &[String]) -> bool {
    kinds.is_empty()
        || name
            .rsplit_once('.')
            .is_some_and(|(_, end)| kinds.contains(&end.to_lowercase()))
}

/// What an assignment asks for, by its settings: the text people accept is that of the assignment, when it has one.
#[must_use]
pub fn of(settings: &Settings) -> Rules {
    let hands = text(settings, HAND_IN);
    let files = hands != "text";
    let declaration = text(settings, DECLARATION_TEXT);
    let max_grade = number(settings, MAX_GRADE);
    Rules {
        text: matches!(hands, "text" | "both"),
        max_words: Some(whole(settings, MAX_WORDS)).filter(|most| *most > 0),
        max_files: if files {
            whole(settings, MAX_FILES).max(1)
        } else {
            0
        },
        max_file_size: whole(settings, MAX_FILE_MB).max(1) * 1024 * 1024,
        file_kinds: kinds(text(settings, FILE_KINDS)).0,
        drafts: on(settings, DRAFTS),
        asks_declaration: on(settings, DECLARATION),
        declaration: Some(declaration.to_owned()).filter(|text| !text.is_empty()),
        pass_grade: max_grade.and_then(|_| number(settings, PASS_GRADE)),
        max_grade,
    }
}

/// What is wrong with the settings of an assignment, field by field: dates out of order, kinds of files that are none,
/// and a grade that passes above the highest.
#[must_use]
pub fn problems(settings: &Settings) -> Vec<FieldError> {
    let date = |key: &str| Timestamp::parse_rfc3339(text(settings, key)).ok();
    let (opens, due, cutoff) = (date("opens_at"), date("due_at"), date("cutoff_at"));
    let mut problems = Vec::new();
    if let (Some(opens), Some(due)) = (opens, due)
        && due <= opens
    {
        problems.push(FieldError::new("settings.due_at", "after"));
    }
    if let Some(cutoff) = cutoff
        && (due.is_some_and(|due| cutoff < due) || opens.is_some_and(|opens| cutoff <= opens))
    {
        problems.push(FieldError::new("settings.cutoff_at", "after"));
    }
    if !kinds(text(settings, FILE_KINDS)).1 {
        problems.push(FieldError::new(format!("settings.{FILE_KINDS}"), "format"));
    }
    let max = number(settings, MAX_GRADE);
    if max.is_some_and(|max| number(settings, PASS_GRADE).is_some_and(|pass| pass > max)) {
        problems.push(FieldError::new(format!("settings.{PASS_GRADE}"), "max"));
    }
    problems
}

/// Where a piece of work stands, to know whether it may change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stand {
    /// Its state; none before there is any.
    pub state: Option<State>,
    /// When it was given back, the last time.
    pub returned_at: Option<Timestamp>,
    /// Whether it was graded since it was handed in.
    pub graded: bool,
}

/// Why somebody cannot change their work at a moment; none when they can. What was given back is open again although
/// the last moment to hand in had passed by then, until one that comes later.
#[must_use]
pub fn closed(values: &Values, now: Timestamp, stand: Stand, drafts: bool) -> Option<Closed> {
    let ended = match values.window(now) {
        Window::Early => return Some(Closed::NotOpen),
        Window::Open | Window::Late => false,
        Window::Closed => {
            let ends = [values.closes_at, values.cutoff_at].into_iter().flatten().min();
            stand.state != Some(State::Returned) || ends > stand.returned_at
        }
    };
    match stand.state {
        Some(State::Submitted) if stand.graded => Some(Closed::Graded),
        _ if ended => Some(Closed::Ended),
        Some(State::Submitted) if drafts => Some(Closed::HandedIn),
        _ => None,
    }
}

/// Whether somebody may take back what they handed in.
#[must_use]
pub fn may_take_back(values: &Values, now: Timestamp, stand: Stand) -> bool {
    stand.state == Some(State::Submitted) && closed(values, now, stand, false).is_none()
}

/// Whether something was handed in past the due date.
#[must_use]
pub fn late(values: &Values, handed_in_at: Option<Timestamp>) -> bool {
    match (handed_in_at, values.due_at) {
        (Some(at), Some(due)) => at > due,
        _ => false,
    }
}
