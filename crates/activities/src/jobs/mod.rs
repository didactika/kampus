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
// @package   kampus-activities
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The jobs of activities, run by the task runner: the daily purges of the course modules whose time in the recycle bin
//! ended and of the visits a campus keeps no longer.

use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::Activities;

/// The jobs of this module.
pub const JOBS: &[JobDeclaration] = &[
    JobDeclaration {
        code: "activities.purge",
        summary: "Remove the course modules whose time in the recycle bin ended",
        max_attempts: 3,
        backoff_seconds: 300,
        timeout_seconds: 1800,
        concurrency: Some("all"),
        run: purge,
    },
    JobDeclaration {
        code: "activities.purge_visits",
        summary: "Remove the visits to courses and activities each campus keeps no longer",
        max_attempts: 3,
        backoff_seconds: 300,
        timeout_seconds: 1800,
        concurrency: Some("all"),
        run: purge_visits,
    },
];

/// The schedules of this module.
pub const SCHEDULES: &[ScheduleDeclaration] = &[
    ScheduleDeclaration {
        job: "activities.purge",
        cron: "30 3 * * *",
        time_zone: "UTC",
    },
    ScheduleDeclaration {
        job: "activities.purge_visits",
        cron: "45 3 * * *",
        time_zone: "UTC",
    },
];

/// Runs the purge of visits.
fn purge_visits(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services.service::<Activities>()?.purge_visits().await?;
        Ok(())
    })
}

/// Runs the purge.
fn purge(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services.service::<Activities>()?.purge(run.services).await?;
        Ok(())
    })
}
