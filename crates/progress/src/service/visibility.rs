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
// @package   kampus-progress
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! What of the progress of a person rests on grades the reader may not see: how a course module ended, and the
//! criteria of a course a grade decides, are told only when the grade behind them is shown to the reader. Where
//! the person has no grade yet nothing is hidden.

use std::collections::HashMap;

use kampus_access::{Actor, PrincipalId};
use kampus_common::Result;
use kampus_courses::CourseId;
use kampus_records::HiddenGrades;

use crate::{ActivityState, CourseProgress, Criterion, Progress};

/// The grades of a person a reader may not see in a course.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    /// What is hidden from the reader.
    hidden: HiddenGrades,
}

impl Seen {
    /// A state with how it ended taken out when it rests on a grade the reader does not see.
    pub(crate) fn state(&self, mut found: ActivityState) -> ActivityState {
        if self.hidden.modules.contains(&found.course_module) {
            found.state = found.state.without_outcome();
        }
        found
    }

    /// Where a person stands with every criterion a hidden grade decides marked hidden, and not met.
    pub(crate) fn progress(&self, mut progress: CourseProgress) -> CourseProgress {
        for state in &mut progress.criteria {
            let hidden = match &state.criterion {
                Criterion::Activity { module, required } => {
                    required == "passed" && self.hidden.modules.contains(module)
                }
                Criterion::Grade { record, .. } => self.hidden.records.contains(record),
                Criterion::Date { .. }
                | Criterion::Duration { .. }
                | Criterion::RoleApproval { .. }
                | Criterion::Course { .. } => false,
            };
            if hidden {
                state.met = false;
                state.hidden = true;
            }
        }
        progress
    }
}

impl Progress {
    /// The grades of each of some people an actor may not see in a course; someone from whom nothing is hidden is left
    /// out.
    ///
    /// # Errors
    ///
    /// `unavailable` when the grades cannot be read.
    pub(crate) async fn seen(
        &self,
        actor: &Actor,
        course: CourseId,
        accounts: &[PrincipalId],
    ) -> Result<HashMap<PrincipalId, Seen>> {
        Ok(self
            .records
            .hidden_grades(actor, course, accounts)
            .await?
            .into_iter()
            .map(|(account, hidden)| (account, Seen { hidden }))
            .collect())
    }
}
