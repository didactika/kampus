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
// @package   kampus-enrol
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The report enrolment offers: how many people were enrolled each month.

use kampus_module::{ReportColumn, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace};

use crate::permissions::ENROLMENT_READ;

/// The report of the enrolments of each month.
pub const MONTHLY: &str = "enrol.monthly";

/// The reports of this module.
pub const REPORTS: &[ReportDeclaration] = &[ReportDeclaration {
    code: MONTHLY,
    summary: "How many enrolments were made each month in a campus, of how many people and in how many courses",
    icon: "calendar_month",
    place: ReportPlace::Campus,
    permission: ENROLMENT_READ,
    filters: &[ReportFilter::Period],
    columns: &[
        ReportColumn::new("month", ReportHolds::Month),
        ReportColumn::new("made", ReportHolds::Number),
        ReportColumn::new("people", ReportHolds::Number),
        ReportColumn::new("courses", ReportHolds::Number),
    ],
    writes_to: false,
    read: crate::service::monthly::report,
}];
