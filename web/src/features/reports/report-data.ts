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

/** What the page of a report reads on the server: the report, its first page as the address asks for it, and what it is narrowed by. */

import { cache } from "react";

import { optional } from "../../api/server";
import type { Section } from "../../api/types";
import { requestI18n } from "../../i18n/server";
import { modulesOf } from "../course/course-data";
import { askedOf } from "../lists/address";
import { TABLE_SIZE } from "../lists/pages";
import type { Served } from "../lists/usePagedRead";
import { filterOf, reportAddress, type ReportRows, rowsOf, usualOf, waits } from "./asked";
import type { OfferedReports, Report, ReportExport, ReportPage, ReportSchedule } from "./types";

/** Nothing to read. */
const NONE: OfferedReports = { reports: [], exports: false, writes: false };

/** An activity a report may be about. */
export interface ActivityChoice {
  readonly id: string;
  readonly title: string;
  /** The section it is in. */
  readonly section: string;
}

/** What the page of a report shows. */
export interface ReportData {
  readonly report: Report;
  /** Whether the person may take it to a file. */
  readonly exports: boolean;
  /** Whether they may write to those it lists. */
  readonly writes: boolean;
  /** The first page and where it was read; nothing for a report that waits for a choice. */
  readonly served: Served<ReportRows> | null;
  /** The files of it the person asked for. */
  readonly files: readonly ReportExport[];
  /** The ways it is sent that the person arranged. */
  readonly schedules: readonly ReportSchedule[];
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly activities: readonly ActivityChoice[];
}

/** `await offeredReports(campus)`: the reports the person may read in a campus or a course. */
export const offeredReports = cache((scope: string) => optional<OfferedReports>(`/reports/scopes/${scope}/reports`, NONE));

/** The activities of a course the person sees, in its order. */
async function activitiesOf(course: string): Promise<readonly ActivityChoice[]> {
  const [{ t }, sections] = await Promise.all([requestI18n(), optional<Section[]>(`/courses/courses/${course}/sections`, [])]);
  const lists = await modulesOf(course, sections);
  return sections.flatMap((section, at) => (lists[at] ?? []).map(({ id, title }) => ({ id, title, section: section.title ?? t("builder.section.untitled") })));
}

/** `await reportData(scope, code, await searchParams, course)`: a report of a campus or of a course, or nothing when there is none for the person. */
export async function reportData(scope: string, code: string, params: Readonly<Record<string, string | readonly string[] | undefined>>, course?: string): Promise<ReportData | null> {
  const { reports, exports, writes } = await offeredReports(scope);
  const report = reports.find((one) => one.code === code);
  if (!report) return null;
  const asked = askedOf(usualOf(report), params);
  const address = reportAddress(scope, report, asked)(TABLE_SIZE);
  const [page, files, schedules, groups, activities] = await Promise.all([
    waits(report, asked) ? null : optional<ReportPage>(address, { rows: [], next: null, total: 0 }),
    exports ? optional<ReportExport[]>(`/reports/scopes/${scope}/exports`, []) : [],
    exports ? optional<ReportSchedule[]>(`/reports/scopes/${scope}/schedules`, []) : [],
    course && filterOf(report, "group") ? optional<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${course}/groups`, []) : [],
    course && filterOf(report, "activity") ? activitiesOf(course) : [],
  ]);
  return { report, exports, writes: writes && report.writes_to, served: page && { address, page: rowsOf(page) }, files: files.filter((file) => file.report === code), schedules: schedules.filter((one) => one.report === code), groups: groups.map(({ id, name }) => ({ id, name })), activities };
}
