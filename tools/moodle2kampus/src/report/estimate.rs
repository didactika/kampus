//! About how long what is left takes a person who knows both platforms, and how much of the whole is done. It is a sum of
//! simple weights, the same for every plugin, so two conversions can be compared; it is not a promise.

use std::collections::BTreeMap;

use serde::Serialize;

use super::files::{FileState, Progress};
use crate::analysis::{Analysis, Role};
use crate::equivalence::State;
use crate::model::{Element, Model, NoteState};
use crate::write::Written;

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
    /// A function, whatever its length.
    pub(super) const FUNCTION: usize = 8;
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
    files: &[FileState],
) -> Estimate {
    let mut left = Vec::new();
    let mut add = |what: &'static str, count: usize, minutes: usize| {
        if minutes > 0 {
            left.push(Part { what, count, minutes });
        }
    };
    let role_of = |path: &str| analysis.files.iter().find(|f| f.path == path).map(|f| f.role);
    let functions: Vec<usize> = analysis
        .functions
        .iter()
        .chain(analysis.classes.iter().flat_map(|c| &c.methods))
        .filter(|f| role_of(&f.file).is_some_and(super::files::holds_code))
        .map(|f| f.lines)
        .collect();
    let lines: usize = functions.iter().sum();
    add(
        "Functions to write",
        functions.len(),
        functions.len() * minutes::FUNCTION + lines * minutes::TEN_LINES / 10,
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
    add("Things to check", to_check, to_check * minutes::TO_CHECK);
    left.sort_by_key(|part| std::cmp::Reverse(part.minutes));
    let remaining: usize = left.iter().map(|p| p.minutes).sum();
    let ready = ready(model);
    let done = ready * 100 / (ready + remaining).max(1);
    Estimate {
        done: u8::try_from(done).unwrap_or(100),
        hours_from: (remaining * 7 / 10).div_ceil(60),
        hours_to: (remaining * 15 / 10).div_ceil(60),
        left,
        files: Progress::ALL
            .iter()
            .map(|state| (state.code(), files.iter().filter(|f| f.state == *state).count()))
            .collect(),
        functions: functions.len(),
        functions_written: 0,
    }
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
