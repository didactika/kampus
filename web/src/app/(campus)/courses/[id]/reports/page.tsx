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

/** The reports of a course, for whoever may read any. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { courseTitle } from "../../../../../features/course/frame/course-title";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { offeredReports } from "../../../../../features/reports/report-data";
import { ReportList } from "../../../../../features/reports/ReportList";

/** The props of the page. */
interface ReportsProps {
  readonly params: Promise<{ readonly id: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ReportsProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.reports");
}

/** The list of the reports of a course. */
export default async function CourseReportsPage({ params }: ReportsProps) {
  const { id } = await params;
  const open = await openCourse(id);
  if (!open?.course.enters) notFound();
  const { reports } = await offeredReports(open.course.scope);
  if (!reports.length) notFound();
  return <ReportList course={id} reports={reports} />;
}
