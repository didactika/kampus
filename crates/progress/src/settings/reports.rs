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

//! The reports progress offers: who took part in an activity and who did not, and who completed a course.

use kampus_module::{ReportColumn, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace};

use crate::permissions::VIEW_ALL;
use crate::service::declared_reports;

/// The report of who took part in an activity.
pub const PARTICIPATION: &str = "progress.participation";

/// The report of who completed a course.
pub const COMPLETION: &str = "progress.completion";

/// Those who took part.
pub const TOOK_PART: &str = "took_part";

/// Those who are expected to and did not.
pub const MISSING: &str = "missing";

/// Those who opened it and did not take part.
pub const OPENED: &str = "opened";

/// Those who completed the course.
pub const COMPLETED: &str = "completed";

/// Those who did not yet.
pub const IN_PROGRESS: &str = "in_progress";

/// The reports of this module.
pub const REPORTS: &[ReportDeclaration] = &[
    ReportDeclaration {
        code: PARTICIPATION,
        summary: "Who took part in an activity and who is expected to and did not, as its type tells it",
        icon: "how_to_reg",
        place: ReportPlace::Course,
        permission: VIEW_ALL,
        filters: &[
            ReportFilter::Activity { required: true },
            ReportFilter::Show {
                values: &[TOOK_PART, MISSING],
            },
            ReportFilter::Search,
            ReportFilter::Group,
        ],
        columns: &[
            ReportColumn::new("person", ReportHolds::Person),
            ReportColumn::new("state", ReportHolds::Value),
            ReportColumn::new("at", ReportHolds::Instant),
            ReportColumn::new("opened", ReportHolds::Instant),
        ],
        writes_to: true,
        read: declared_reports::participation,
    },
    ReportDeclaration {
        code: COMPLETION,
        summary: "Where everybody stands in a course and when they completed it",
        icon: "verified",
        place: ReportPlace::Course,
        permission: VIEW_ALL,
        filters: &[
            ReportFilter::Show {
                values: &[COMPLETED, IN_PROGRESS],
            },
            ReportFilter::Search,
            ReportFilter::Group,
        ],
        columns: &[
            ReportColumn::new("person", ReportHolds::Person),
            ReportColumn::new("state", ReportHolds::Value),
            ReportColumn::new("done", ReportHolds::Share),
            ReportColumn::new("at", ReportHolds::Instant),
        ],
        writes_to: true,
        read: declared_reports::completion,
    },
];
