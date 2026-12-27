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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The job of the assignment: telling, a day before, those who have not handed in yet.

use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::Assignments;

/// Tells those whose work is due soon.
pub const DUE_SOON: &str = "activity_assignment.tell_due_soon";

/// The jobs of this plugin.
pub const JOBS: &[JobDeclaration] = &[JobDeclaration {
    code: DUE_SOON,
    summary: "Tell those who have not handed in an assignment that is due soon",
    max_attempts: 3,
    backoff_seconds: 300,
    timeout_seconds: 1800,
    concurrency: Some("all"),
    run: tell_due_soon,
}];

/// The schedules of this plugin.
pub const SCHEDULES: &[ScheduleDeclaration] = &[ScheduleDeclaration {
    job: DUE_SOON,
    cron: "20 * * * *",
    time_zone: "UTC",
}];

/// Tells them.
fn tell_due_soon(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move {
        run.services
            .service::<Assignments>()?
            .tell_due_soon(run.services)
            .await
            .map(drop)
    })
}
