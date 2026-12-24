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


/**
 * The grades of a course: for whoever reads its grader report, the report, how the course grades and the exports; for
 * whoever learns in it, their own.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { CourseWithOwners, Grade, Scale, ScopeSetting, Tree } from "../../../../../api/types";
import { MyGrades } from "../../../../../features/course/grades/MyGrades";
import { GradesView } from "../../../../../features/course/grades/GradesView";
import { NO_RECORDS } from "../../../../../features/course/course-data";
import { showsGrades } from "../../../../../features/course/grades/show";
import { type ExportView, GRADE_TABS, ordered, type ReportPage } from "../../../../../features/course/grades/types";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { GRADED, gradesAddress } from "../../../../../features/course/reports";
import { askedOf } from "../../../../../features/lists/address";
import { TABLE_SIZE } from "../../../../../features/lists/pages";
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

/** The grades of a course. */
export default async function GradesPage({ params, searchParams }: GradesProps) {
  const { id } = await params;
  const asked = await searchParams;
  const tab = GRADE_TABS.find((value) => value === asked["tab"]) ?? "report";
  // The other tabs only ask whether the person may read the report, with a page of one row.
  const address = gradesAddress(id, askedOf(GRADED, asked))(tab === "report" ? TABLE_SIZE : 1);
  const open = await openCourse(id);
  if (!open) notFound();
  const { course, can } = open;
  if (!can.has("records.view_all")) {
    const own = can.has("records.view_own") ? await optional<Grade[] | null>(`/records/courses/${id}/my-grades`, null) : null;
    if (!own) notFound();
    const records = await optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS);
    return <MyGrades course={id} grades={own} records={ordered(records.records, records.categories)} showing={records} />;
  }
  const page = await optional<ReportPage | null>(address, null);
  if (!page) notFound();
  const [tree, exports, scales, settings] = await Promise.all([
    optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS),
    tab === "exports" ? optional<ExportView[]>(`/records/courses/${id}/exports`, []) : Promise.resolve([] as ExportView[]),
    tab === "setup" || tab === "scales" ? optional<Scale[]>(`/records/courses/${id}/scales`, []) : Promise.resolve([] as Scale[]),
    tab === "scales" ? optional<ScopeSetting[]>(`/settings/scopes/${course.scope}`, []) : Promise.resolve([] as ScopeSetting[]),
  ]);
  return <GradesView course={{ id, full_name: course.full_name, scope: course.scope }} tab={tab} records={ordered(tree.records, tree.categories)} categories={tree.categories} people={{ address, page }} exports={exports} showing={tree} grading={{ scales, settings: settings.filter(showsGrades), installed: INSTALLED }} />;
}
