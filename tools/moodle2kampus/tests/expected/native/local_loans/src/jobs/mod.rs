// This file is part of local_loans, a plugin of Kampus.
//
// Converted from local_loans 1.2.0 (2026050102) with moodle2kampus on 2026-12-24, which changed it.
//
// Copyright 2026 Example Workshop <workshop@example.org>
//
// This program is free software: you can redistribute it and/or modify it under the terms of the
// GNU General Public License as published by the Free Software Foundation, version 3 of
// the License, or (at your option) any later version. It comes WITHOUT ANY WARRANTY; without even the implied
// warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the licence for more details:
// <https://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the plugin does in the background. A job may run twice, so it does nothing the second time.

use kampus_module::{JobDeclaration, JobFuture, JobRun, ScheduleDeclaration};

use crate::Loans;

/// The jobs of this plugin.
pub const JOBS: &[JobDeclaration] = &[JobDeclaration {
    code: "local_loans.send_reminders",
    summary: "Remind whoever has something past its time",
    max_attempts: 3,
    backoff_seconds: 300,
    timeout_seconds: 900,
    concurrency: Some("all"),
    run: send_reminders,
}];

/// When they run by themselves.
pub const SCHEDULES: &[ScheduleDeclaration] = &[ScheduleDeclaration {
    job: "local_loans.send_reminders",
    cron: "28 7 * * 1-5",
    time_zone: "UTC",
}];

/// Remind whoever has something past its time.
fn send_reminders(run: JobRun<'_>) -> JobFuture<'_> {
    Box::pin(async move { run.services.service::<Loans>()?.send_reminders().await })
}
