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


/** The grades of a course, for whoever reads its grader report: the report, how the course grades and the exports. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { CourseWithOwners, Scale, ScopeSetting, Tree } from "../../../../../api/types";
import { GradesView } from "../../../../../features/course/grades/GradesView";
import { NO_RECORDS } from "../../../../../features/course/course-data";
import { showsGrades } from "../../../../../features/course/grades/show";
import { type ExportView, GRADE_TABS, type ReportRow, ordered } from "../../../../../features/course/grades/types";
import { requestI18n } from "../../../../../i18n/server";
import INSTALLED from "../../../../../plugins/installed.generated.json";

/** The props of the page. */
interface GradesProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: GradesProps): Promise<Metadata> {
  const { t } = await requestI18n();
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${(await params).id}`, null);
  return { title: `${t("grades.title")} · ${course?.full_name ?? ""}` };
}

/** How many people a page of the report gives at most, and how many are read in all. */
const PAGE = 200;
const MOST = 5000;

/** Every person with grades in the course, read a page at a time from the first one. */
async function everyGraded(course: string, first: { readonly rows: readonly ReportRow[]; readonly next: string | null }): Promise<ReportRow[]> {
  const rows = [...first.rows];
  let next = first.next;
  while (next && rows.length < MOST) {
    const page = await optional<{ readonly rows: readonly ReportRow[]; readonly next: string | null }>(`/records/courses/${course}/grader-report?limit=${PAGE}&after=${encodeURIComponent(next)}`, { rows: [], next: null });
    rows.push(...page.rows);
    next = page.next;
  }
  return rows;
}

/** The grades of a course. */
export default async function GradesPage({ params, searchParams }: GradesProps) {
  const { id } = await params;
  const asked = (await searchParams)["tab"];
  const tab = GRADE_TABS.find((value) => value === asked) ?? "report";
  const [course, report] = await Promise.all([
    optional<CourseWithOwners | null>(`/courses/courses/${id}`, null),
    optional<{ readonly rows: readonly ReportRow[]; readonly next: string | null } | null>(`/records/courses/${id}/grader-report?limit=${PAGE}`, null),
  ]);
  if (!course || report === null) notFound();
  const [tree, participants, exports, graded, scales, settings] = await Promise.all([
    optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS),
    tab === "report" ? optional<{ readonly account: string; readonly name: string }[]>(`/enrol/courses/${id}/participants`, []) : Promise.resolve([]),
    tab === "exports" ? optional<ExportView[]>(`/records/courses/${id}/exports`, []) : Promise.resolve([] as ExportView[]),
    tab === "report" ? everyGraded(id, report) : Promise.resolve([] as ReportRow[]),
    tab === "setup" || tab === "scales" ? optional<Scale[]>(`/records/courses/${id}/scales`, []) : Promise.resolve([] as Scale[]),
    tab === "scales" ? optional<ScopeSetting[]>(`/settings/scopes/${course.scope}`, []) : Promise.resolve([] as ScopeSetting[]),
  ]);
  const names = Object.fromEntries(participants.map((p) => [p.account, p.name]));
  // A row for every participant, graded or not yet, then the people who have grades but no longer take part.
  const people = new Set(participants.map((p) => p.account));
  const known = new Map(graded.map((r) => [r.account, r]));
  const rows: ReportRow[] = [
    ...[...people].map((account) => known.get(account) ?? { account, active: true, grades: [] }),
    ...graded.filter((r) => !people.has(r.account)).map((r) => ({ ...r, active: false })),
  ].sort((a, b) => Number(b.active) - Number(a.active) || (names[a.account] ?? a.account).localeCompare(names[b.account] ?? b.account));
  return <GradesView course={{ id, full_name: course.full_name, scope: course.scope }} tab={tab} records={ordered(tree.records, tree.categories)} categories={tree.categories} rows={rows} names={names} exports={exports} showing={tree} grading={{ scales, settings: settings.filter(showsGrades), installed: INSTALLED }} />;
}
