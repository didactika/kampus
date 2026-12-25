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
// @package   kampus-activity-survey
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The job of the survey: reminding those who did not answer.

use kampus_access::Actor;
use kampus_common::Error;
use kampus_module::{JobDeclaration, JobFuture, JobRun};
use serde::Deserialize;

use crate::Surveys;

/// Reminds those who are expected to answer a survey and did not.
pub const REMIND: &str = "activity_survey.remind";

/// The jobs of this plugin.
pub const JOBS: &[JobDeclaration] = &[JobDeclaration {
    code: REMIND,
    summary: "Remind those who did not answer a survey",
    max_attempts: 5,
    backoff_seconds: 60,
    timeout_seconds: 600,
    concurrency: Some("module"),
    run: remind,
}];

/// What the job needs.
#[derive(Debug, Deserialize)]
struct Asked {
    /// The survey, by its course module.
    module: kampus_activities::ModuleId,
    /// Whoever asked for it, whose people it reaches.
    by: kampus_access::PrincipalId,
    /// Which reminder it is, so that nobody is told twice of the same.
    reminder: uuid::Uuid,
}

/// Reminds them. Without a survey there is nobody to remind.
fn remind(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        if run.payload["module"].is_null() {
            return Ok(());
        }
        let asked: Asked = serde_json::from_value(run.payload.clone())
            .map_err(|_| Error::validation("activity_survey.reminder_invalid", Vec::new()))?;
        run.services
            .service::<Surveys>()?
            .tell_missing(
                &Actor::Principal(asked.by),
                asked.module,
                asked.reminder,
                run.services,
            )
            .await
            .map(drop)
    })
}
