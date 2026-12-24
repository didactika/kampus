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
// @package   tools/moodle2kampus
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! About how long what is left takes a person who knows both platforms, and how much of the whole is done. It is a sum of
//! simple weights, the same for every plugin, so two conversions can be compared; it is not a promise.

use std::collections::BTreeMap;

use serde::Serialize;

use super::files::{FileState, Progress};
use crate::analysis::{Analysis, FunctionSymbol, Role};
use crate::equivalence::State;
use crate::model::{Element, LogicState, Model, NoteState};
use crate::write::{Form, Written};

/// The name of the pages and the scripts.
pub(super) const PAGES: &str = "Pages and scripts";

/// The name of the tests.
pub(super) const TESTS: &str = "Tests to write again";

/// The name of the functions.
pub(super) const FUNCTIONS: &str = "Functions to write";

/// The minutes of each thing that a person would write by hand.
mod minutes {
    /// A table, with its columns.
    pub(super) const TABLE: usize = 25;
    /// An operation, with its types.
    pub(super) const OPERATION: usize = 25;
    /// A view.
    pub(super) const VIEW: usize = 40;
    /// A permission, a setting, an event, a listener, a job, a notification or a cache.
    pub(super) const DECLARATION: usize = 6;
    /// Ten texts.
    pub(super) const TEN_TEXTS: usize = 5;
    /// The crate or the package itself.
    pub(super) const FRAME: usize = 60;
    /// Something to do.
    pub(super) const TO_DO: usize = 20;
    /// Something to check.
    pub(super) const TO_CHECK: usize = 4;
    /// One of the things a note says the same of.
    pub(super) const ITEM: usize = 1;
    /// A function, whatever its length.
    pub(super) const FUNCTION: usize = 8;
    /// A function the converter wrote, to read it.
    pub(super) const WRITTEN: usize = 2;
    /// Ten lines of a function.
    pub(super) const TEN_LINES: usize = 12;
    /// Something of the platform that a person decides, the first time.
    pub(super) const DECISION: usize = 15;
    /// Ten lines of a script or a page.
    pub(super) const TEN_LINES_OF_PAGE: usize = 10;
    /// Ten lines of a test.
    pub(super) const TEN_LINES_OF_TEST: usize = 6;
}

/// How much is done and how much is left.
#[derive(Debug, Clone, Serialize)]
pub struct Estimate {
    /// How much of the whole work is done, from 0 to 100.
    pub done: u8,
    /// The hours that are left, at least.
    pub hours_from: usize,
    /// The hours that are left, at most.
    pub hours_to: usize,
    /// The hours of a person each part takes, those that take more first.
    pub left: Vec<Part>,
    /// How many files there are in each state.
    pub files: BTreeMap<&'static str, usize>,
    /// How many functions the plugin has.
    pub functions: usize,
    /// How many of them are written.
    pub functions_written: usize,
}

/// A part of what is left.
#[derive(Debug, Clone, Serialize)]
pub struct Part {
    /// What it is.
    pub what: &'static str,
    /// How many there are.
    pub count: usize,
    /// The minutes they take.
    pub minutes: usize,
}

/// Estimates what is left of a conversion.
pub(super) fn estimate(
    analysis: &Analysis,
    model: &Model,
    written: &Written,
    form: Form,
    files: &[FileState],
) -> Estimate {
    let mut left = Vec::new();
    let mut add = |what: &'static str, count: usize, minutes: usize| {
        if minutes > 0 {
            left.push(Part { what, count, minutes });
        }
    };
    let role_of = |path: &str| analysis.files.iter().find(|f| f.path == path).map(|f| f.role);
    let functions: Vec<(usize, bool)> = analysis
        .functions
        .iter()
        .chain(analysis.classes.iter().flat_map(|c| &c.methods))
        .filter(|f| role_of(&f.file).is_some_and(|role| super::files::holds_code(role) && !declares(role, f)))
        .map(|f| (f.lines, form == Form::Native && is_written(model, f)))
        .collect();
    let (done, waiting): (Vec<_>, Vec<_>) = functions.iter().partition(|(_, written)| *written);
    let lines_of = |list: &[(usize, bool)]| list.iter().map(|(lines, _)| lines).sum::<usize>();
    add(
        FUNCTIONS,
        waiting.len(),
        by_hand(waiting.len(), lines_of(&waiting)),
    );
    add(
        "Written functions to read",
        done.len(),
        done.len() * minutes::WRITTEN,
    );
    let decisions = analysis
        .uses
        .iter()
        .filter(|u| !u.places.is_empty() && (!u.known || u.state == State::Manual))
        .count();
    add(
        "Decisions about what the platform did",
        decisions,
        decisions * minutes::DECISION,
    );
    let of_role = |roles: &[Role]| -> (usize, usize) {
        let found: Vec<usize> = files
            .iter()
            .filter(|f| f.state == Progress::Left && roles.contains(&f.role))
            .map(|f| f.lines)
            .collect();
        (found.len(), found.iter().sum())
    };
    let (count, lines) = of_role(&[Role::Page, Role::Script]);
    add(
        "Pages and scripts",
        count,
        lines * minutes::TEN_LINES_OF_PAGE / 10,
    );
    let (count, lines) = of_role(&[Role::Test]);
    add(
        "Tests to write again",
        count,
        lines * minutes::TEN_LINES_OF_TEST / 10,
    );
    let notes = |state: NoteState| {
        model
            .notes
            .iter()
            .chain(&written.notes)
            .filter(|n| n.state == state)
            .count()
    };
    let to_do = notes(NoteState::Do);
    add("Things to do", to_do, to_do * minutes::TO_DO);
    let to_check = notes(NoteState::Check);
    let things: usize = model
        .notes
        .iter()
        .chain(&written.notes)
        .filter(|n| n.state == NoteState::Check)
        .map(|n| n.list.len())
        .sum();
    add(
        "Things to check",
        to_check,
        to_check * minutes::TO_CHECK + things * minutes::ITEM,
    );
    left.sort_by_key(|part| std::cmp::Reverse(part.minutes));
    let remaining: usize = left.iter().map(|p| p.minutes).sum();
    let ready = ready(model) + by_hand(done.len(), lines_of(&done));
    let share = ready * 100 / (ready + remaining).max(1);
    Estimate {
        done: u8::try_from(share).unwrap_or(100),
        hours_from: rough((remaining * 7 / 10).div_ceil(60)),
        hours_to: rough((remaining * 15 / 10).div_ceil(60)),
        left,
        files: Progress::ALL
            .iter()
            .map(|state| (state.code(), files.iter().filter(|f| f.state == *state).count()))
            .collect(),
        functions: functions.len(),
        functions_written: done.len(),
    }
}

/// Whether a function only declares something, which is converted with the rest of what the plugin declares.
fn declares(role: Role, function: &FunctionSymbol) -> bool {
    let name = function.name.as_str();
    match role {
        Role::External => name.ends_with("_parameters") || name.ends_with("_returns"),
        Role::Task => name == "get_name",
        _ => false,
    }
}

/// Whether the converter wrote a function.
fn is_written(model: &Model, function: &FunctionSymbol) -> bool {
    model
        .pieces
        .iter()
        .any(|p| p.logic.state == LogicState::Written && p.file == function.file && p.line == function.line)
}

/// The minutes a person takes to write some functions.
const fn by_hand(functions: usize, lines: usize) -> usize {
    functions * minutes::FUNCTION + lines * minutes::TEN_LINES / 10
}

/// Some hours, by tens when they are many: nobody knows them better than that.
fn rough(hours: usize) -> usize {
    if hours < 100 { hours } else { (hours + 5) / 10 * 10 }
}

/// The minutes a person would have taken to write what the converter wrote.
fn ready(model: &Model) -> usize {
    let declarations = model.permissions.len()
        + model.settings.len()
        + model.events.len()
        + model.listeners.len()
        + model.jobs.len()
        + model.notifications.len()
        + model.caches.len()
        + model.shown.as_ref().map_or(0, |s| 1 + s.fields.len());
    let texts: usize = model.strings.values().map(std::collections::BTreeMap::len).sum();
    let views = model
        .views
        .iter()
        .filter(|v| v.root.iter().any(|e| !matches!(e, Element::Pending { .. })))
        .count();
    minutes::FRAME
        + model.tables.len() * minutes::TABLE
        + model.operations.len() * minutes::OPERATION
        + views * minutes::VIEW
        + declarations * minutes::DECLARATION
        + texts * minutes::TEN_TEXTS / 10
}
