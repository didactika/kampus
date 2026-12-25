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

//! The conversion in a few sentences, for whoever decides about the plugin and does not program: how much of it is
//! ready, what its people lose and what a developer has to do.

use std::collections::BTreeSet;

use serde::Serialize;

use super::Estimate;
use crate::analysis::Analysis;
use crate::model::{Element, Model, NoteState};
use crate::write::{Form, Written};

/// The conversion in a few sentences.
#[derive(Debug, Clone, Serialize)]
pub struct Brief {
    /// Whether it can be used, in one or two sentences.
    pub verdict: String,
    /// What is ready.
    pub ready: Vec<String>,
    /// What people had and do not have now.
    pub lost: Vec<String>,
    /// What a developer has to do.
    pub developer: Vec<String>,
}

/// Says a conversion in a few sentences.
pub(super) fn brief(
    analysis: &Analysis,
    model: &Model,
    written: &Written,
    form: Form,
    estimate: &Estimate,
) -> Brief {
    Brief {
        verdict: verdict(model, form, estimate),
        ready: ready(model, form),
        lost: lost(analysis, model, written, form),
        developer: developer(analysis, model, written, estimate),
    }
}

/// How many there are of something, with its name in singular or plural.
fn count(number: usize, one: &str, many: &str) -> Option<String> {
    match number {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{number} {many}")),
    }
}

/// Whether it can be used.
fn verdict(model: &Model, form: Form, estimate: &Estimate) -> String {
    let kind = model.identity.kind;
    let waits = if form == Form::Installable && !matches!(kind, "local" | "widget") {
        format!(
            "No campus can install it: installable plugins of the type {kind} do not run yet. Convert it as a native plugin, or \
             wait for that type. "
        )
    } else {
        String::new()
    };
    if estimate.functions > estimate.functions_written || estimate.done < 95 {
        format!(
            "{waits}The plugin cannot be used yet. About {} % of the work is done, and a developer needs between {} and {} hours \
             for the rest.",
            estimate.done, estimate.hours_from, estimate.hours_to
        )
    } else {
        format!(
            "{waits}The plugin is written. A developer needs up to {} hours to check it before people use it.",
            estimate.hours_to.max(1)
        )
    }
}

/// What is ready.
fn ready(model: &Model, form: Form) -> Vec<String> {
    let native = form == Form::Native;
    let views = model
        .views
        .iter()
        .filter(|v| v.root.iter().any(|e| !matches!(e, Element::Pending { .. })))
        .count();
    let fields = model.shown.as_ref().map_or(0, |s| s.fields.len());
    [
        count(
            model.tables.len(),
            "place for its data, joined to the people and the courses it is about",
            "places for its data, joined to the people and the courses they are about",
        ),
        count(
            model.permissions.len(),
            "permission, with the roles that hold it",
            "permissions, with the roles that hold them",
        ),
        count(model.settings.len() + fields, "setting", "settings"),
        count(
            model.strings.len(),
            "language with its texts",
            "languages with their texts",
        ),
        count(views, "design of a screen", "designs of screens"),
        count(
            model.notifications.len() * usize::from(native),
            "type of notification",
            "types of notification",
        ),
        count(
            model.jobs.len(),
            "schedule of a task in the background",
            "schedules of tasks in the background",
        ),
        (!model.personal.is_empty()).then(|| {
            "The personal data it keeps is given to its owner, and erased, when they ask".to_owned()
        }),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What people had and do not have now.
fn lost(analysis: &Analysis, model: &Model, written: &Written, form: Form) -> Vec<String> {
    let mut found: Vec<String> = analysis
        .uses
        .iter()
        .filter(|u| !u.lost.is_empty() && !u.places.is_empty())
        .map(|u| u.lost.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let deaf = model
        .notes
        .iter()
        .chain(&written.notes)
        .filter(|n| n.state == NoteState::Left && n.file == "db/events.php")
        .map(|n| n.list.len().max(1))
        .sum();
    found.extend(count(
        deaf,
        "thing it did when something happened in the campus, which Kampus does not tell",
        "things it did when something happened in the campus, which Kampus does not tell",
    ));
    if form == Form::Installable {
        found.extend(count(
            model.notifications.len(),
            "type of notification, unless the campus sends it with a rule",
            "types of notification, unless the campus sends them with rules",
        ));
        found.extend(count(
            model.operations.len(),
            "operation that other systems could ask it for",
            "operations that other systems could ask it for",
        ));
    }
    if !model.tables.is_empty() {
        found.push("What people wrote in it until now: bringing their data is a separate task".to_owned());
    }
    found
}

/// What a developer has to do.
fn developer(analysis: &Analysis, model: &Model, written: &Written, estimate: &Estimate) -> Vec<String> {
    let unknown = analysis
        .uses
        .iter()
        .filter(|u| !u.known && !u.places.is_empty())
        .count();
    let notes = |state: NoteState| {
        model
            .notes
            .iter()
            .chain(&written.notes)
            .filter(|n| n.state == state)
            .count()
    };
    let part = |what: &str| {
        estimate
            .left
            .iter()
            .find(|p| p.what == what)
            .map_or(0, |p| p.count)
    };
    [
        count(
            estimate.functions - estimate.functions_written.min(estimate.functions),
            "piece of what the plugin does, to write",
            "pieces of what the plugin does, to write",
        ),
        count(
            estimate.functions_written.min(estimate.functions),
            "piece already written, to read against what the plugin did",
            "pieces already written, to read against what the plugin did",
        ),
        count(
            part(super::estimate::PAGES),
            "page or script, to make again as a screen of Kampus",
            "pages and scripts, to make again as screens of Kampus",
        ),
        count(
            part(super::estimate::TESTS),
            "file of tests, to write again",
            "files of tests, to write again",
        ),
        count(
            unknown,
            "thing the converter does not know, to decide what takes its place",
            "things the converter does not know, to decide what takes their place",
        ),
        count(
            notes(NoteState::Do),
            "thing to do, listed below",
            "things to do, listed below",
        ),
        count(
            notes(NoteState::Check),
            "thing to check, listed below",
            "things to check, listed below",
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}
