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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The jobs of the forum: telling those who follow it of a message, and what happened in a day to whoever takes it at once.

use kampus_common::Error;
use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};
use uuid::Uuid;

use crate::Forums;

/// Tells of a message to those who follow its discussion or its forum.
pub const TELL: &str = "activity_forum.tell";

/// Sends each person who takes it once a day what happened in their forums.
pub const SUMMARISE: &str = "activity_forum.summarise";

/// The jobs of this plugin.
pub const JOBS: &[JobDeclaration] = &[
    JobDeclaration {
        code: TELL,
        summary: "Tell those who follow a forum of a message",
        max_attempts: 5,
        backoff_seconds: 60,
        timeout_seconds: 900,
        concurrency: Some("message"),
        run: tell,
    },
    JobDeclaration {
        code: SUMMARISE,
        summary: "Send what happened in the forums to whoever takes it once a day",
        max_attempts: 3,
        backoff_seconds: 600,
        timeout_seconds: 3_600,
        concurrency: Some("all"),
        run: summarise,
    },
];

/// The schedules of this plugin.
pub const SCHEDULES: &[ScheduleDeclaration] = &[ScheduleDeclaration {
    job: SUMMARISE,
    cron: "0 17 * * *",
    time_zone: "UTC",
}];

/// Tells of a message. Without one there is nothing to tell.
fn tell(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        if run.payload["message"].is_null() {
            return Ok(());
        }
        let message: Uuid = serde_json::from_value(run.payload["message"].clone())
            .map_err(|_| Error::validation("activity_forum.job_invalid", Vec::new()))?;
        run.services
            .service::<Forums>()?
            .tell(message, run.services)
            .await
            .map(drop)
    })
}

/// Sends the summaries of the day.
fn summarise(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Forums>()?
            .summarise(run.services)
            .await
            .map(drop)
    })
}
