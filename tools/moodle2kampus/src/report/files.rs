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

//! What became of each file of the plugin.

use serde::Serialize;

use crate::analysis::{Analysis, FileReport, Role};
use crate::model::{LogicState, Model, NoteState, name};
use crate::write::{Form, Written};

/// How far a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Progress {
    /// A person has to write what it did.
    Left,
    /// It is converted, and there is something to do about it.
    Partly,
    /// It is converted, and there is something to check.
    ToCheck,
    /// It is converted.
    Converted,
    /// Kampus does not need it.
    NotNeeded,
}

impl Progress {
    /// Every state, from what asks for more to what asks for nothing.
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Partly,
        Self::ToCheck,
        Self::Converted,
        Self::NotNeeded,
    ];

    /// Its name for people.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "To write",
            Self::Partly => "Partly converted",
            Self::ToCheck => "To check",
            Self::Converted => "Converted",
            Self::NotNeeded => "Not needed",
        }
    }

    /// Its name in the page.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Partly => "partly",
            Self::ToCheck => "to_check",
            Self::Converted => "converted",
            Self::NotNeeded => "not_needed",
        }
    }
}

/// A file of the plugin, with what became of it.
#[derive(Debug, Clone, Serialize)]
pub struct FileState {
    /// Its path.
    pub path: String,
    /// What it was for.
    pub role: Role,
    /// Its lines.
    pub lines: usize,
    /// How far it is.
    pub state: Progress,
    /// The files it became.
    pub into: Vec<String>,
    /// What to know, in one sentence.
    pub about: String,
}

/// The state of each file, those that ask for more first.
pub(super) fn states(analysis: &Analysis, model: &Model, written: &Written, form: Form) -> Vec<FileState> {
    let mut found: Vec<FileState> = analysis
        .files
        .iter()
        .map(|file| state(file, analysis, model, written, form))
        .collect();
    found.sort_by(|a, b| (a.state, &a.path).cmp(&(b.state, &b.path)));
    found
}

/// The state of a file.
fn state(file: &FileReport, analysis: &Analysis, model: &Model, written: &Written, form: Form) -> FileState {
    let into: Vec<String> = candidates(file, model, form)
        .into_iter()
        .filter(|path| written.plugin.get(path).is_some() || written.beside.get(path).is_some())
        .collect();
    let (base, about) = match (form, file.role) {
        (Form::Installable, Role::Services | Role::Messages | Role::Caches) => (
            Progress::Left,
            "An installed plugin declares none of its own: see what does the same.",
        ),
        (Form::Installable, Role::Privacy) => (
            Progress::Converted,
            "The campus exports and erases the accounts of its tables by itself.",
        ),
        (_, role) => fate(role),
    };
    let notes = |state: NoteState| {
        model
            .notes
            .iter()
            .filter(|n| n.file == file.path && n.state == state)
            .count()
    };
    let functions = analysis.functions.iter().filter(|f| f.file == file.path).count()
        + analysis
            .classes
            .iter()
            .filter(|c| c.file == file.path)
            .map(|c| c.methods.len())
            .sum::<usize>();
    let pieces = |state: Option<LogicState>| {
        model
            .pieces
            .iter()
            .filter(|p| {
                form == Form::Native && p.file == file.path && state.is_none_or(|s| p.logic.state == s)
            })
            .count()
    };
    let declared = matches!(file.role, Role::External | Role::Task)
        .then(|| functions.saturating_sub(pieces(None)))
        .unwrap_or_default();
    let written = pieces(Some(LogicState::Written));
    let (state, about) = match base {
        Progress::Left if written > 0 && written + declared >= functions => (
            Progress::ToCheck,
            "What it did is written: read it before anybody uses it.".to_owned(),
        ),
        Progress::Left if written > 0 || pieces(Some(LogicState::Partly)) > 0 => (
            Progress::Partly,
            format!("{written} of its {} functions are written.", functions - declared),
        ),
        Progress::Left if functions == 0 && holds_code(file.role) && file.role != Role::Page => (
            Progress::NotNeeded,
            "It has no function: what it declares went with the rest.".to_owned(),
        ),
        Progress::NotNeeded | Progress::Left => (base, about.to_owned()),
        _ if notes(NoteState::Do) > 0 => (Progress::Partly, format!("{about} Something is left to do.")),
        _ if notes(NoteState::Check) > 0 => {
            (Progress::ToCheck, format!("{about} Something is to be checked."))
        }
        _ => (Progress::Converted, about.to_owned()),
    };
    FileState {
        path: file.path.clone(),
        role: file.role,
        lines: file.lines,
        state,
        into,
        about,
    }
}

/// Whether a file of a role is functions and classes.
pub(super) const fn holds_code(role: Role) -> bool {
    matches!(
        role,
        Role::External
            | Role::Task
            | Role::Output
            | Role::Form
            | Role::Logic
            | Role::Page
            | Role::Command
            | Role::Hooks
            | Role::Lifecycle
    )
}

/// What becomes of the files of a role, before looking at one.
const fn fate(role: Role) -> (Progress, &'static str) {
    match role {
        Role::Manifest => (Progress::Converted, "Who the plugin is."),
        Role::Schema => (Progress::Converted, "Its tables, with their foreign keys."),
        Role::Upgrade => (
            Progress::Converted,
            "The changes of its tables, inside the first upgrade step or after it.",
        ),
        Role::Capabilities => (
            Progress::Converted,
            "Its permissions, with the roles that hold them.",
        ),
        Role::Services => (Progress::Converted, "Its operations."),
        Role::Observers => (Progress::Converted, "Its listeners."),
        Role::Tasks => (Progress::Converted, "Its jobs, with their schedules."),
        Role::Messages => (Progress::Converted, "Its types of notification."),
        Role::Caches => (Progress::Converted, "Its places in the cache."),
        Role::Settings => (Progress::Converted, "Its settings."),
        Role::Strings => (Progress::Converted, "Its texts."),
        Role::Template => (Progress::Converted, "A view."),
        Role::Privacy => (Progress::Converted, "What is exported and erased of each person."),
        Role::Event => (Progress::Converted, "An event it publishes."),
        Role::Hooks => (
            Progress::Left,
            "Kampus changes no page from a plugin: see what each hook was for.",
        ),
        Role::Declaration => (
            Progress::Left,
            "A declaration without an equal: see what it was for.",
        ),
        Role::Lifecycle => (
            Progress::Left,
            "What it did when it was installed is a default, or something a person does once.",
        ),
        Role::Task => (
            Progress::Left,
            "What a job does: its functions are declared and wait to be written.",
        ),
        Role::External => (
            Progress::Left,
            "What an operation does: its types are written and its functions wait.",
        ),
        Role::Output => (
            Progress::Left,
            "It prepared a page: an operation gives the data and a view shows it.",
        ),
        Role::Form => (
            Progress::Left,
            "A form: its fields are of the dialog or of the settings that take its place.",
        ),
        Role::Logic => (Progress::Left, "The logic of the plugin."),
        Role::Page => (
            Progress::Left,
            "A page: a view of the client takes its place, with the data of an operation.",
        ),
        Role::Command => (Progress::Left, "A command: a job, or an operation, does it."),
        Role::Script => (
            Progress::Left,
            "A script of the browser: a component does it, with its own state.",
        ),
        Role::Style => (Progress::NotNeeded, "The design system gives the look."),
        Role::Asset => (
            Progress::Left,
            "A picture or a resource: use an icon of the design system, or bring it.",
        ),
        Role::Test => (
            Progress::Left,
            "A test: write what it proves against the converted plugin.",
        ),
        Role::Backup => (
            Progress::NotNeeded,
            "Kampus copies and archives what the plugin declares, without code of its own.",
        ),
        Role::Built => (Progress::NotNeeded, "It is built from another file."),
        Role::Repository => (
            Progress::NotNeeded,
            "It is of the repository and not of the plugin.",
        ),
        Role::Vendored => (
            Progress::Left,
            "It is of others: look for the same in the campus, or in a package that is kept.",
        ),
    }
}

/// The files a file may have become.
fn candidates(file: &FileReport, model: &Model, form: Form) -> Vec<String> {
    let view = || {
        file.path
            .strip_prefix("templates/")
            .and_then(|p| p.strip_suffix(".mustache"))
            .map(name::snake)
    };
    let language = || {
        let folder = file.path.strip_prefix("lang/")?.split('/').next()?;
        let (start, place) = folder.split_once('_').unwrap_or((folder, ""));
        Some(if place.is_empty() {
            start.to_owned()
        } else {
            format!("{start}-{}", place.to_ascii_uppercase())
        })
    };
    if form == Form::Installable {
        return match file.role {
            Role::Strings => language().map_or_default(|l| vec![format!("strings/{l}.json")]),
            Role::Template => view().map_or_default(|v| vec![format!("views/{v}.json")]),
            Role::Manifest
            | Role::Schema
            | Role::Upgrade
            | Role::Capabilities
            | Role::Observers
            | Role::Tasks
            | Role::Settings
            | Role::Event => vec!["kampus-plugin.toml".to_owned()],
            _ => Vec::new(),
        };
    }
    let fixed: &[&str] = match file.role {
        Role::Manifest => &["Cargo.toml", "version.toml", "src/module.rs"],
        Role::Schema | Role::Upgrade => &["src/db/steps.rs"],
        Role::Capabilities => &["src/permissions/mod.rs", "src/permissions/templates.rs"],
        Role::Services | Role::External => &["src/http/mod.rs", "src/model/messages.rs"],
        Role::Observers => &["src/observers/mod.rs"],
        Role::Tasks | Role::Task => &["src/jobs/mod.rs"],
        Role::Messages => &["src/settings/notifications.rs"],
        Role::Caches => &["src/settings/caches.rs"],
        Role::Settings => &["src/settings/campus.rs"],
        Role::Privacy => &["src/privacy/mod.rs"],
        Role::Event => &["src/events/mod.rs"],
        Role::Form => &["src/settings/customise.rs", "src/settings/activities.rs"],
        _ => &[],
    };
    let mut found: Vec<String> = fixed.iter().map(|p| (*p).to_owned()).collect();
    match file.role {
        Role::Strings => found.extend(language().map(|l| format!("web/strings/{l}.json"))),
        Role::Template => {
            if let Some(view) = view() {
                let view = name::pascal(&view);
                found.push(format!("web/src/views/{view}.tsx"));
                found.push(format!("views/{view}.tsx"));
            }
        }
        _ => {}
    }
    for piece in model.pieces.iter().filter(|p| p.file == file.path) {
        let path = format!("src/service/{}.rs", piece.module);
        if !found.contains(&path) {
            found.push(path);
        }
    }
    found
}
