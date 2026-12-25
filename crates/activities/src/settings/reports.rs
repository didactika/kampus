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

//! The reports activities offers: who opened what in a course and when, and who has not come in.

use kampus_module::{ReportColumn, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace};

use crate::permissions::VISITS_VIEW;
use crate::service::visit_report;

/// The report of who opened what in a course.
pub const VISITS: &str = "activities.visits";

/// The report of who has not come into a course.
pub const ABSENT: &str = "activities.absent";

/// The reports of this module.
pub const REPORTS: &[ReportDeclaration] = &[
    ReportDeclaration {
        code: VISITS,
        summary: "Who opened a course and its activities, day by day, the latest first",
        icon: "history",
        place: ReportPlace::Course,
        permission: VISITS_VIEW,
        filters: &[
            ReportFilter::Search,
            ReportFilter::Period,
            ReportFilter::Activity { required: false },
            ReportFilter::Group,
        ],
        columns: &[
            ReportColumn::new("person", ReportHolds::Person),
            ReportColumn::new("place", ReportHolds::Activity),
            ReportColumn::new("first", ReportHolds::Instant),
            ReportColumn::new("last", ReportHolds::Instant),
            ReportColumn::new("times", ReportHolds::Number),
        ],
        writes_to: false,
        read: visit_report::visits,
    },
    ReportDeclaration {
        code: ABSENT,
        summary: "Who takes part in a course and has not opened it for some days",
        icon: "person_off",
        place: ReportPlace::Course,
        permission: VISITS_VIEW,
        filters: &[
            ReportFilter::Days {
                min: 1,
                max: 365,
                default: 7,
            },
            ReportFilter::Search,
            ReportFilter::Group,
        ],
        columns: &[
            ReportColumn::new("person", ReportHolds::Person),
            ReportColumn::new("last", ReportHolds::Instant),
        ],
        writes_to: true,
        read: visit_report::absent,
    },
];
