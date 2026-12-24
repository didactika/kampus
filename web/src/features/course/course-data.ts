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
 * What the page of a course reads once, on the server, for the person of the request: the course and its category,
 * its sections with their activities, and the progress, grades and dates of the person. Every widget of the page
 * takes what it shows from here, so none asks the API again. A part the person may not see, or that the installation
 * does not offer, is empty; without the course itself there is nothing to show and it fails.
 */

import { optional, serverApi } from "../../api/server";
import { typeIcon, type ModuleType } from "./builder/types";
import { inlineTexts } from "./inline";
import type { ActivityState, CalendarItem, Category, CourseModule, CourseWithOwners, Grade, Section, Tree } from "../../api/types";

/** The days of dates read ahead, the most a widget may show. */
export const DAYS_AHEAD = 90;

/** An activity the person marks done themselves, with whether they marked it. */
export interface Mark {
  readonly course_module: string;
  readonly marked: boolean;
}

/** The records of a course that has none, or that the person may not see. */
export const NO_RECORDS: Tree = { categories: [], records: [], scales: [], letters: null, display: { kind: "points", decimals: 2 } };

/** What the page of a course read. */
export interface CourseData {
  readonly course: CourseWithOwners;
  readonly categoryPath: string | null;
  readonly sections: readonly Section[];
  /** Its activities, section by section, those kept out of the page of the course too. */
  readonly modules: readonly (readonly CourseModule[])[];
  readonly progress: readonly ActivityState[];
  /** The activities that ask something of a person to be done, the ones that count towards progress. */
  readonly tracked: readonly string[];
  /** The activities the person marks done themselves, each with whether they marked it. */
  readonly marks: readonly Mark[];
  /** The icon of each type of activity, by its code. */
  readonly icons: Readonly<Record<string, string>>;
  /** The text of each activity shown in the content of the course, by its identifier; the others have a page. */
  readonly inline: Readonly<Record<string, string>>;
  readonly grades: readonly Grade[];
  /** The grade records the grades are of, with the scales, the letters and the way the course shows them. */
  readonly records: Tree;
  readonly items: readonly CalendarItem[];
}

/** The course modules of a course, section by section, as the person may see them. */
export async function modulesOf(course: string, sections: readonly Section[]): Promise<CourseModule[][]> {
  const bySection = new Map<string, CourseModule[]>(sections.map((section) => [section.id, []]));
  for (const module of await optional<CourseModule[]>(`/activities/courses/${course}/course-modules`, [])) bySection.get(module.section)?.push(module);
  return [...bySection.values()];
}

/** The types of activity of the campus. */
export const typesOf = (): Promise<ModuleType[]> => optional<ModuleType[]>("/activities/types", []);

/** The icon of each type of activity, by its code. */
export const iconsOf = (types: readonly ModuleType[]): Readonly<Record<string, string>> => Object.fromEntries(types.map((type) => [type.code, typeIcon(type)]));

/** What the page of a course lists of its activities: one kept out of the page is opened by its address. */
export function listed(modules: readonly (readonly CourseModule[])[]): CourseModule[][] {
  return modules.map((list) => list.filter((m) => m.on_course_page));
}

/** Reads what the page of a course shows: all of it for whoever enters the course, and only what the catalogue tells for whoever does not. */
export async function courseData(id: string): Promise<CourseData> {
  const course = await serverApi<CourseWithOwners>(`/courses/courses/${id}`);
  if (!course.enters) {
    const category = await optional<Category | null>(`/courses/categories/${course.category}`, null);
    return { course, categoryPath: category?.name ?? null, sections: [], modules: [], progress: [], tracked: [], marks: [], icons: {}, inline: {}, grades: [], records: NO_RECORDS, items: [] };
  }
  const from = new Date();
  const to = new Date(from.getTime() + DAYS_AHEAD * 24 * 3600 * 1000);
  const window = `from=${encodeURIComponent(from.toISOString())}&to=${encodeURIComponent(to.toISOString())}`;
  const listing = serverApi<Section[]>(`/courses/courses/${id}/sections`);
  const [sections, category, modules, tree, grades, progress, items, marks, rules, types] = await Promise.all([
    listing,
    optional<Category | null>(`/courses/categories/${course.category}`, null),
    listing.then((all) => modulesOf(id, all)),
    optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS),
    optional<Grade[]>(`/records/courses/${id}/my-grades`, []),
    optional<ActivityState[]>(`/progress/courses/${id}/my-progress`, []),
    optional<CalendarItem[]>(`/calendar/courses/${id}/calendar?${window}`, []),
    optional<Mark[]>(`/progress/courses/${id}/my-marks`, []),
    optional<{ readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []),
    typesOf(),
  ]);
  return {
    course,
    categoryPath: category?.name ?? null,
    sections,
    modules,
    progress,
    tracked: rules.map((r) => r.course_module),
    marks,
    icons: iconsOf(types),
    inline: inlineTexts(types, modules),
    grades,
    records: tree,
    items,
  };
}
