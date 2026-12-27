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

/** The courses of a person as the server of the client reads them, for a page or for a widget. */

import type { Schema } from "@kampus/sdk";
import { cache } from "react";

import { optional, serverApi } from "../../api/server";
import { TABLE_SIZE } from "../lists/pages";
import type { Served } from "../lists/usePagedRead";
import { myCoursesAddress, readMyCourses, readMyGrades, USUALLY, type MyAsked, type MyCoursesCounts, type OwnCourses, type OwnGrades } from "./my-courses";

/** The first page of the courses of the person for what is asked of them, and where it was read. */
export async function servedCourses(campus: string, asked: Partial<MyAsked>, language: string, limit: number = TABLE_SIZE): Promise<Served<OwnCourses>> {
  const address = myCoursesAddress(campus, { ...USUALLY, ...asked }, language)(limit);
  return { address, page: await readMyCourses(address, serverApi) };
}

/** The first page of the totals of the person in their courses, for a text searched in them. */
export async function servedGrades(campus: string, q: string, language: string): Promise<Served<OwnGrades>> {
  const address = myCoursesAddress(campus, { ...USUALLY, q }, language)(TABLE_SIZE);
  return { address, page: await readMyGrades(address, serverApi) };
}

/** How many courses the person has in each view. */
export async function myCoursesCounts(campus: string, language: string): Promise<MyCoursesCounts> {
  return (await serverApi<Schema<"MyCourses">>(myCoursesAddress(campus, USUALLY, language)(1))).counts;
}

/** The most courses in progress that are asked about at once. */
const IN_PROGRESS = 100;

/** The courses the person has in progress, by name, read once for a page; none for who takes part in no course. */
export const coursesInProgress = cache(async (campus: string, language: string): Promise<{ readonly id: string; readonly title: string }[]> => {
  const page = await optional<Schema<"MyCourses"> | null>(myCoursesAddress(campus, { ...USUALLY, view: "in_progress" }, language)(IN_PROGRESS), null);
  return (page?.items ?? []).map(({ course }) => ({ id: course.id, title: course.full_name }));
});

/** The first courses of the person in a view, with how far they have gone in each. */
export async function myCourses(campus: string, asked: Partial<MyAsked>, language: string, limit?: number): Promise<OwnCourses> {
  return (await servedCourses(campus, asked, language, limit)).page;
}
