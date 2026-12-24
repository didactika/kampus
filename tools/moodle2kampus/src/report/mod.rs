//! What was converted and what is left: each file, each function, each thing of the platform without an equal, what a
//! person has to do and about how long it takes.

mod estimate;
mod files;
mod html;
mod markdown;

use serde::Serialize;

use crate::analysis::Analysis;
use crate::equivalence::State;
use crate::model::{Model, Note, NoteState};
use crate::write::{Form, Written};

pub use estimate::Estimate;
pub use files::{FileState, Progress};
pub use html::render as html;
pub use markdown::render as markdown;

/// Which plugin it was and which it is.
#[derive(Debug, Clone, Serialize)]
pub struct Subject {
    /// The component it was.
    pub source: String,
    /// The version it was.
    pub source_version: String,
    /// The component it is.
    pub component: String,
    /// The type it is.
    pub kind: &'static str,
    /// `native` or `installable`.
    pub form: &'static str,
    /// What it is, in one sentence.
    pub summary: String,
    /// Its licence.
    pub license: String,
    /// The day it was converted.
    pub date: String,
}

/// Something of the platform the plugin uses that is not the same with another name.
#[derive(Debug, Clone, Serialize)]
pub struct Api {
    /// What it is, as the code names it.
    pub source: String,
    /// What it is in Kampus; empty when there is nothing or nobody knows.
    pub target: String,
    /// `adapted`, `manual`, `none` or `unknown`.
    pub state: &'static str,
    /// What to know.
    pub note: String,
    /// Where it is used, as `file:line`.
    pub places: Vec<String>,
}

/// A function of the plugin.
#[derive(Debug, Clone, Serialize)]
pub struct Function {
    /// What it was.
    pub source: String,
    /// Where it was, as `file:line`.
    pub place: String,
    /// The function it is.
    pub name: String,
    /// The file that has it.
    pub file: String,
    /// Whether it is written.
    pub written: bool,
}

/// What was converted and what is left.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// The plugin.
    pub plugin: Subject,
    /// How much is done and how much is left.
    pub estimate: Estimate,
    /// Each file.
    pub files: Vec<FileState>,
    /// Each function the converter found a place for.
    pub functions: Vec<Function>,
    /// What a person has to do.
    pub to_do: Vec<Note>,
    /// What a person has to check.
    pub to_check: Vec<Note>,
    /// What was left out, and why.
    pub left_out: Vec<Note>,
    /// What the plugin uses of the platform that asks for a decision, what nobody knows first.
    pub platform: Vec<Api>,
}

/// Reports a conversion.
#[must_use]
pub fn report(analysis: &Analysis, model: &Model, written: &Written, form: Form, date: &str) -> Report {
    let identity = &model.identity;
    let notes = |state: NoteState| -> Vec<Note> {
        model
            .notes
            .iter()
            .chain(&written.notes)
            .filter(|n| n.state == state)
            .cloned()
            .collect()
    };
    let files = files::states(analysis, model, written, form);
    Report {
        plugin: Subject {
            source: identity.source.clone(),
            source_version: identity.source_version.clone(),
            component: identity.component.clone(),
            kind: identity.kind,
            form: match form {
                Form::Native => "native",
                Form::Installable => "installable",
            },
            summary: identity.summary.clone(),
            license: identity.license.clone(),
            date: date.to_owned(),
        },
        estimate: estimate::estimate(analysis, model, written, &files),
        functions: model
            .pieces
            .iter()
            .map(|piece| Function {
                source: piece.source.clone(),
                place: format!("{}:{}", piece.file, piece.line),
                name: piece.name.clone(),
                file: format!("src/service/{}.rs", piece.module),
                written: false,
            })
            .collect(),
        to_do: notes(NoteState::Do),
        to_check: notes(NoteState::Check),
        left_out: notes(NoteState::Left),
        platform: platform(analysis),
        files,
    }
}

/// What the plugin uses of the platform that asks for a decision.
fn platform(analysis: &Analysis) -> Vec<Api> {
    let mut found: Vec<Api> = analysis
        .uses
        .iter()
        .filter(|u| u.state != State::Direct || !u.known)
        .map(|u| Api {
            source: u.api.clone(),
            target: u.target.clone(),
            state: match (u.known, u.state) {
                (false, _) => "unknown",
                (_, State::Direct | State::Adapted) => "adapted",
                (_, State::Manual) => "manual",
                (_, State::None) => "none",
            },
            note: u.note.clone(),
            places: u
                .places
                .iter()
                .map(|p| format!("{}:{}", p.file, p.line))
                .collect(),
        })
        .collect();
    let order = |state: &str| {
        ["unknown", "manual", "none", "adapted"]
            .iter()
            .position(|s| *s == state)
    };
    found.sort_by(|a, b| {
        (order(a.state), std::cmp::Reverse(a.places.len()), &a.source).cmp(&(
            order(b.state),
            std::cmp::Reverse(b.places.len()),
            &b.source,
        ))
    });
    found
}
