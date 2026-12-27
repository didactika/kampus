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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The pages of a course as its frame offers them: the tabs, and those of its menu, each to whoever may use it. */

/** The group of the pages beside the index of the course: its first page and its activities. */
export const READING = "(reading)";

/** A page of a course beside its first one. */
export interface CoursePlace {
  /** Its part of the address; the first page has none. */
  readonly id: string;
  /** The key of its name. */
  readonly label: string;
  readonly icon: string;
  /** The permissions that open it, any of which is enough; whoever enters the course opens one without any. */
  readonly needs?: readonly string[];
}

/** The tabs, the most used first. */
const TABS: readonly CoursePlace[] = [
  { id: "", label: "course.page.itself", icon: "school" },
  { id: "settings", label: "course.page.settings", icon: "settings", needs: ["courses.course.update"] },
  { id: "participants", label: "course.page.participants", icon: "groups", needs: ["enrol.enrolment.read"] },
  { id: "grades", label: "course.page.grades", icon: "grading", needs: ["records.view_all", "records.view_own"] },
  { id: "activities", label: "course.page.activities", icon: "task_alt" },
  { id: "progress", label: "course.page.progress", icon: "trending_up", needs: ["progress.view_all", "progress.manage", "progress.view_own"] },
];

/** The pages used now and then, in the menu at the end of the tabs. */
const MORE: readonly CoursePlace[] = [
  { id: "calendar", label: "course.page.calendar", icon: "calendar_month" },
  { id: "permissions", label: "course.page.permissions", icon: "shield_person", needs: ["access.review"] },
  { id: "reports", label: "course.page.reports", icon: "bar_chart", needs: ["activities.visits.view", "progress.view_all"] },
  { id: "log", label: "course.page.log", icon: "history", needs: ["events.audit.view"] },
  { id: "bin", label: "course.page.bin", icon: "delete", needs: ["activities.module.manage"] },
];

/** The pages of a course a person is offered. */
export interface CoursePlaces {
  readonly tabs: readonly CoursePlace[];
  readonly more: readonly CoursePlace[];
}

/** `coursePlaces(await abilitiesIn(course.scope))`: the tabs and the menu of a course for whoever holds some permissions in it. */
export function coursePlaces(can: ReadonlySet<string>): CoursePlaces {
  const offered = ({ needs }: CoursePlace) => !needs || needs.some((permission) => can.has(permission));
  return { tabs: TABS.filter(offered), more: MORE.filter(offered) };
}

/** `courseHref(course.id, "grades")`: the address of a course, or of one of its pages. */
export function courseHref(course: string, page = ""): string {
  return `/courses/${course}${page ? `/${page}` : ""}`;
}

/** The page of a course an address is of, from the parts of it after the course: those of a section are its permissions. */
export function placeOf(parts: readonly string[]): string {
  return parts[0] === "sections" ? "permissions" : (parts[0] ?? "");
}
