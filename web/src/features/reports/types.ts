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
// @package   web
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What the pages of the reports read, by the names they use. */

import type { Schema } from "@kampus/sdk";

/** The reports the person may read in a campus or a course. */
export type OfferedReports = Schema<"OfferedReports">;

/** One of them. */
export type Report = Schema<"OfferedReport">;

/** What a report may be narrowed by. */
export type ReportFilter = Schema<"ReportFilter">;

/** What a cell tells. */
export type ReportCell = Schema<"ReportCell">;

/** A page of a report. */
export type ReportPage = Schema<"ReportPage">;

/** What became of a message to the people of a report. */
export type WrittenToMany = Schema<"WrittenToMany">;

/** A report the person took to a file. */
export type ReportExport = Schema<"ReportExport">;

/** A report the person has sent by email. */
export type ReportSchedule = Schema<"ReportSchedule">;

/** How often. */
export type ReportEvery = Schema<"ReportEvery">;

/** Somebody it may be sent to. */
export type ReportReader = Schema<"ReportReader">;
