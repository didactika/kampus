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
// @package   kampus-reports
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The jobs of reports: the files people asked for, written when they ask and every five minutes as a safety net, and
//! those whose week ended, removed each day.

use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::Reports;

/// The job that writes the files people asked for.
pub const EXPORT_JOB: &str = "reports.export";

/// The jobs of this module.
pub const JOBS: &[JobDeclaration] = &[
    JobDeclaration {
        code: EXPORT_JOB,
        summary: "Write the files of the reports that were asked for",
        max_attempts: 3,
        backoff_seconds: 60,
        timeout_seconds: 1_800,
        concurrency: Some("all"),
        run: export,
    },
    JobDeclaration {
        code: "reports.export_expire",
        summary: "Remove the files of reports whose week ended",
        max_attempts: 3,
        backoff_seconds: 300,
        timeout_seconds: 600,
        concurrency: Some("all"),
        run: expire,
    },
];

/// The schedules of this module.
pub const SCHEDULES: &[ScheduleDeclaration] = &[
    ScheduleDeclaration {
        job: EXPORT_JOB,
        cron: "*/5 * * * *",
        time_zone: "UTC",
    },
    ScheduleDeclaration {
        job: "reports.export_expire",
        cron: "15 5 * * *",
        time_zone: "UTC",
    },
];

/// Writes the files that wait.
fn export(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        let reports = run.services.service::<Reports>()?;
        while reports.run_exports(run.services).await? > 0 {}
        Ok(())
    })
}

/// Removes the files whose week ended.
fn expire(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Reports>()?
            .expire_exports(run.services)
            .await?;
        Ok(())
    })
}
