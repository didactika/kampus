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
// @package   kampus-courses
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

//! The report courses offers: how much the files of each course take.

use kampus_files::permissions::QUOTA_MANAGE;
use kampus_module::{ReportColumn, ReportDeclaration, ReportFilter, ReportHolds, ReportPlace};

/// The report of what the files of each course take.
pub const STORAGE: &str = "courses.storage";

/// The reports of this module.
pub const REPORTS: &[ReportDeclaration] = &[ReportDeclaration {
    code: STORAGE,
    summary: "How much the files of each course take, the one that takes most first",
    icon: "hard_drive",
    place: ReportPlace::Campus,
    permission: QUOTA_MANAGE,
    filters: &[ReportFilter::Search],
    columns: &[
        ReportColumn::new("course", ReportHolds::Course),
        ReportColumn::new("used", ReportHolds::Bytes),
        ReportColumn::new("limit", ReportHolds::Bytes),
    ],
    writes_to: false,
    read: crate::service::storage::report,
}];
