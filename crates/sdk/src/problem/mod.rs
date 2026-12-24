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
// @package   kampus-sdk
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What a plugin answers when it does not do what it is asked.

use std::fmt;

pub use crate::bindings::plugin::kampus::plugin::types::{FieldProblem, Problem, ProblemKind};

/// What a plugin answers, or why it does not.
pub type Result<T> = std::result::Result<T, Problem>;

impl Problem {
    /// A problem with a code that does not change, such as `reminders.full`.
    #[must_use]
    pub fn new(kind: ProblemKind, code: impl Into<String>) -> Self {
        Self {
            kind,
            code: code.into(),
            fields: Vec::new(),
        }
    }

    /// What was sent is not right.
    #[must_use]
    pub fn invalid(code: impl Into<String>) -> Self {
        Self::new(ProblemKind::Invalid, code)
    }

    /// The person may not do it.
    #[must_use]
    pub fn denied(code: impl Into<String>) -> Self {
        Self::new(ProblemKind::Denied, code)
    }

    /// There is no such thing, or the person does not see it.
    #[must_use]
    pub fn not_found(code: impl Into<String>) -> Self {
        Self::new(ProblemKind::NotFound, code)
    }

    /// It does not fit what is there now.
    #[must_use]
    pub fn conflict(code: impl Into<String>) -> Self {
        Self::new(ProblemKind::Conflict, code)
    }

    /// The same with what is wrong with a field: the person reads it under that field, and keeps what they wrote.
    #[must_use]
    pub fn field(mut self, field: impl Into<String>, rule: impl Into<String>) -> Self {
        self.fields.push(FieldProblem {
            field: field.into(),
            rule: rule.into(),
        });
        self
    }
}

impl From<serde_json::Error> for Problem {
    fn from(_: serde_json::Error) -> Self {
        Self::invalid("plugins.document_invalid")
    }
}

impl fmt::Display for ProblemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Invalid => "invalid",
            Self::Denied => "denied",
            Self::NotFound => "not found",
            Self::Conflict => "conflict",
            Self::Unavailable => "unavailable",
            Self::Internal => "internal",
        })
    }
}
