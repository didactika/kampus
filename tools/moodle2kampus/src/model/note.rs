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

//! What a person has to know of the conversion.

use serde::Serialize;

/// What a note asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteState {
    /// It was done another way: somebody checks that it is right.
    Check,
    /// It was not done: somebody does it.
    Do,
    /// Nothing takes its place, and it is left out.
    Left,
}

impl NoteState {
    /// Its name in the reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Do => "do",
            Self::Left => "left",
        }
    }
}

/// Something to know, with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    /// What it asks for.
    pub state: NoteState,
    /// The file of the plugin it is about.
    pub file: String,
    /// Its line; 0 for the whole file.
    pub line: usize,
    /// What there is to know, in one or two sentences.
    pub text: String,
}

impl Note {
    /// Something to check.
    #[must_use]
    pub fn check(file: &str, line: usize, text: impl Into<String>) -> Self {
        Self::new(NoteState::Check, file, line, text)
    }

    /// Something to do.
    #[must_use]
    pub fn to_do(file: &str, line: usize, text: impl Into<String>) -> Self {
        Self::new(NoteState::Do, file, line, text)
    }

    /// Something left out.
    #[must_use]
    pub fn left(file: &str, line: usize, text: impl Into<String>) -> Self {
        Self::new(NoteState::Left, file, line, text)
    }

    /// A note.
    fn new(state: NoteState, file: &str, line: usize, text: impl Into<String>) -> Self {
        Self {
            state,
            file: file.to_owned(),
            line,
            text: text.into(),
        }
    }
}
