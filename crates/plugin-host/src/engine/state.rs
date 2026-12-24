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
// @package   kampus-plugin-host
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What the engine knows of a call while it runs: who it is for, what the plugin was granted, and how much it used.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use kampus_common::{Error, ErrorKind};

use super::bindings::kampus::plugin::types::{FieldProblem, Problem, ProblemKind};
use super::limits::{Limits, Meter};
use crate::manifest::capability::Capability;
use crate::platform::{Origin, Platform};

/// How many lines of the log one call writes; the rest are lost.
pub(super) const MAX_LINES: u32 = 100;

/// Why the engine ended a call that asked for too much.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TooManyCalls;

impl fmt::Display for TooManyCalls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the plugin asked the campus for something too many times")
    }
}

impl std::error::Error for TooManyCalls {}

/// The state of a call.
pub(super) struct State {
    /// Who asks, and for whom.
    pub(super) origin: Origin,
    /// What the campus granted the plugin.
    pub(super) granted: Arc<BTreeSet<Capability>>,
    /// The hosts of the internet it may reach.
    pub(super) hosts: Arc<BTreeSet<String>>,
    /// What answers it.
    pub(super) platform: Arc<dyn Platform>,
    /// Whether it only says what to show, and may change nothing.
    pub(super) showing: bool,
    /// Its memory.
    pub(super) meter: Meter,
    /// Its limits.
    pub(super) limits: Limits,
    /// How many times it asked for something.
    pub(super) calls: u32,
    /// How many requests it sent.
    pub(super) requests: u32,
    /// How many lines it wrote in the log.
    pub(super) lines: u32,
}

impl State {
    /// Counts one more thing asked for.
    ///
    /// # Errors
    ///
    /// Ends the call when there were too many.
    pub(super) fn counted(&mut self) -> wasmtime::Result<()> {
        self.calls += 1;
        if self.calls > self.limits.calls {
            return Err(TooManyCalls.into());
        }
        Ok(())
    }

    /// Whether the plugin may change something now. A page is asked for by whoever opens an address, also from another
    /// site, and by whoever only looks as another role: showing something changes nothing, and the person does with an
    /// action what does.
    pub(super) fn changes(&self) -> Result<(), Problem> {
        if self.showing {
            Err(problem(
                &Error::permission_denied("plugins.showing_changes_nothing"),
                &self.origin,
            ))
        } else {
            Ok(())
        }
    }

    /// Whether the plugin was granted something: the campus may take it back while the plugin runs, and the component
    /// was checked against what it was granted when it was loaded.
    pub(super) fn needs(&self, capability: &Capability) -> Result<(), Problem> {
        if self.granted.contains(capability) {
            Ok(())
        } else {
            Err(problem(
                &Error::permission_denied("plugins.capability_missing"),
                &self.origin,
            ))
        }
    }

    /// The answer the plugin gets: an error of the campus goes to the log, and the plugin learns only that it happened.
    pub(super) fn answered<T>(&self, result: kampus_common::Result<T>) -> Result<T, Problem> {
        result.map_err(|error| problem(&error, &self.origin))
    }
}

/// An error as the plugin learns of it.
fn problem(error: &Error, origin: &Origin) -> Problem {
    let kind = match error.kind() {
        ErrorKind::NotFound | ErrorKind::Gone => ProblemKind::NotFound,
        ErrorKind::Unauthenticated | ErrorKind::PermissionDenied => ProblemKind::Denied,
        ErrorKind::Validation | ErrorKind::TooLarge | ErrorKind::UnsupportedType => ProblemKind::Invalid,
        ErrorKind::Conflict | ErrorKind::PreconditionFailed => ProblemKind::Conflict,
        ErrorKind::RateLimited | ErrorKind::Unavailable => ProblemKind::Unavailable,
        ErrorKind::Internal => ProblemKind::Internal,
    };
    let hidden = matches!(kind, ProblemKind::Internal | ProblemKind::Unavailable);
    if hidden {
        tracing::warn!(
            plugin = %origin.component,
            request_id = %origin.call.request_id,
            error = %error.with_causes(),
            "a plugin could not be answered"
        );
    }
    Problem {
        kind,
        code: if kind == ProblemKind::Internal {
            "campus.failed".to_owned()
        } else {
            error.code().to_owned()
        },
        fields: error
            .fields()
            .iter()
            .map(|f| FieldProblem {
                field: f.field.clone(),
                rule: f.rule.clone(),
            })
            .collect(),
    }
}
