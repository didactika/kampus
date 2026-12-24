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

//! What the plugin does by itself: its jobs with their schedules, and its listeners.

use super::Crate;
use crate::model::{Caller, name};
use crate::translate::pieces::of_listener;
use crate::write::text::{doc, quoted};

/// Writes `src/jobs` and `src/observers`.
pub(super) fn write(files: &mut Crate<'_>) {
    if !files.model.jobs.is_empty() {
        jobs(files);
    }
    if !files.model.listeners.is_empty() {
        listeners(files);
    }
}

/// Writes `src/jobs/mod.rs`.
fn jobs(files: &mut Crate<'_>) {
    let model = files.model;
    let component = &model.identity.component;
    let service = &model.identity.service;
    let mut declared = String::new();
    let mut schedules = String::new();
    let mut runs = String::new();
    for job in &model.jobs {
        let caller = Caller::Job {
            name: job.name.clone(),
        };
        let Some(piece) = model.pieces.iter().find(|p| p.caller == caller) else {
            continue;
        };
        let code = quoted(&format!("{component}.{}", job.name));
        let function = name::free(job.name.clone());
        declared.push_str(&format!(
            "JobDeclaration {{ code: {code}, summary: {}, max_attempts: 3, backoff_seconds: 300, timeout_seconds: 900, \
             concurrency: Some(\"all\"), run: {function} }},",
            quoted(&job.summary)
        ));
        if let Some(cron) = &job.schedule {
            schedules.push_str(&format!(
                "ScheduleDeclaration {{ job: {code}, cron: {}, time_zone: \"UTC\" }},",
                quoted(cron)
            ));
        }
        runs.push_str(&doc(&job.summary, 0));
        runs.push_str(&format!(
            "fn {function}(run: JobRun<'_>) -> JobFuture<'_> {{\n    Box::pin(async move {{ \
             run.services.service::<{service}>()?.{}().await }})\n}}\n\n",
            piece.name
        ));
    }
    let (import, schedules) = if schedules.is_empty() {
        ("", String::new())
    } else {
        (
            ", ScheduleDeclaration",
            format!(
                "/// When they run by themselves.\npub const SCHEDULES: &[ScheduleDeclaration] = &[{schedules}];\n\n"
            ),
        )
    };
    files.rust(
        "src/jobs/mod.rs",
        "What the plugin does in the background. A job may run twice, so it does nothing the second time",
        &format!(
            "use kampus_module::{{JobDeclaration, JobFuture, JobRun{import}}};\n\nuse crate::{service};\n\n/// The jobs of \
             this plugin.\npub const JOBS: &[JobDeclaration] = &[{declared}];\n\n{schedules}{}",
            runs.trim_end().to_owned() + "\n"
        ),
    );
}

/// Writes `src/observers/mod.rs`.
fn listeners(files: &mut Crate<'_>) {
    let model = files.model;
    let service = &model.identity.service;
    let mut declared = String::new();
    let mut runs = String::new();
    let mut written: Vec<&str> = Vec::new();
    for listener in &model.listeners {
        let Some(piece) = of_listener(&model.pieces, listener) else {
            continue;
        };
        declared.push_str(&format!(
            "ListenerDeclaration {{ event: {}, name: {}, run: {} }},",
            quoted(&listener.event),
            quoted(&listener.name),
            piece.name
        ));
        if written.contains(&piece.name.as_str()) {
            continue;
        }
        written.push(&piece.name);
        runs.push_str(&doc(&piece.summary, 0));
        runs.push_str(&format!(
            "fn {0}(run: EventRun<'_>) -> JobFuture<'_> {{\n    Box::pin(async move {{ \
             run.services.service::<{service}>()?.{0}(run.event).await }})\n}}\n\n",
            piece.name
        ));
    }
    files.rust(
        "src/observers/mod.rs",
        "What the plugin does when something happens in the campus. An event may come twice, so a listener does nothing the \
         second time",
        &format!(
            "use kampus_module::{{EventRun, JobFuture, ListenerDeclaration}};\n\nuse crate::{service};\n\n/// The listeners of \
             this plugin.\npub const LISTENERS: &[ListenerDeclaration] = &[{declared}];\n\n{}",
            runs.trim_end().to_owned() + "\n"
        ),
    );
}
