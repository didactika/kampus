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
// @package   kampus-users
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The reports users offers about the people of a campus: who has not been in, and how many accounts were made each
//! month.

use kampus_identity::permissions::ACCOUNT_READ;
use kampus_module::{ReportColumn, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace};

use crate::service::counted;

/// The report of who has not been in.
pub const ABSENT: &str = "users.absent";

/// The report of the accounts of each month.
pub const MONTHLY: &str = "users.monthly";

/// The reports of this module.
pub const REPORTS: &[ReportDeclaration] = &[
    ReportDeclaration {
        code: ABSENT,
        summary: "The people of a campus who have not been in for some days, the longest away first",
        icon: "person_off",
        place: ReportPlace::Campus,
        permission: ACCOUNT_READ,
        filters: &[
            ReportFilter::Days {
                min: 1,
                max: 3_650,
                default: 30,
            },
            ReportFilter::Search,
        ],
        columns: &[
            ReportColumn::new("person", ReportHolds::Person),
            ReportColumn::new("last", ReportHolds::Instant),
            ReportColumn::new("created", ReportHolds::Instant),
        ],
        writes_to: true,
        read: counted::absent,
    },
    ReportDeclaration {
        code: MONTHLY,
        summary: "How many accounts were made each month in a campus, and how many until then",
        icon: "calendar_month",
        place: ReportPlace::Campus,
        permission: ACCOUNT_READ,
        filters: &[ReportFilter::Period],
        columns: &[
            ReportColumn::new("month", ReportHolds::Month),
            ReportColumn::new("made", ReportHolds::Number),
            ReportColumn::new("total", ReportHolds::Number),
        ],
        writes_to: false,
        read: counted::monthly,
    },
];
