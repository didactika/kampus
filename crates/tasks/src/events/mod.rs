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
// @package   kampus-tasks
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The events tasks declares: what operators do with the background work. They are published by whoever serves the
//! request, since tasks is below events.

use kampus_module::EventDeclaration;

/// Someone had a failed job done again.
pub const JOB_RETRIED: &str = "tasks.job_retried";

/// Someone cancelled a job.
pub const JOB_CANCELLED: &str = "tasks.job_cancelled";

/// Someone changed when a job is done, with how it was and how it is.
pub const SCHEDULE_CHANGED: &str = "tasks.schedule_changed";

/// Someone had a scheduled job done outside its schedule.
pub const SCHEDULE_RUN: &str = "tasks.schedule_run";

/// An audited event about background work.
const fn told(
    code: &'static str,
    summary: &'static str,
    fields: &'static [&'static str],
) -> EventDeclaration {
    EventDeclaration {
        code,
        version: 1,
        summary,
        fields,
        audited: true,
        personal_fields: &[],
    }
}

/// The event types of this module.
pub const EVENTS: &[EventDeclaration] = &[
    told(
        JOB_RETRIED,
        "Someone had a failed job done again",
        &["job", "type"],
    ),
    told(JOB_CANCELLED, "Someone cancelled a job", &["job", "type"]),
    told(
        SCHEDULE_CHANGED,
        "Someone changed when a job is done",
        &["type", "before", "after"],
    ),
    told(
        SCHEDULE_RUN,
        "Someone had a scheduled job done outside its schedule",
        &["job", "type"],
    ),
];
