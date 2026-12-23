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

/** What the page of an activity reads once, on the server, for the person of the request. */

import { optional } from "../../../api/server";
import type { ActivityState, ActivityValues, CourseModule, CourseWithOwners, Requirement, Section, Tree } from "../../../api/types";
import type { Translate } from "../../../i18n/translator";
import { type ModuleType, typeIcon, typeName } from "../builder/types";
import { modulesOf, type Mark, NO_RECORDS } from "../course-data";
import type { ActivityFrameProps } from "./ActivityFrame";
import { neighbours } from "./neighbours";
import type { Names } from "./requirements";

/** What the page of an activity read. */
export interface ActivityData {
  readonly course: CourseWithOwners;
  readonly module: CourseModule;
  readonly modules: readonly (readonly CourseModule[])[];
  readonly state: ActivityState["state"] | null;
  /** What the person must meet, when they may not open it yet. */
  readonly requirements: readonly Requirement[];
  /** What the frame of the page shows. */
  readonly frame: Omit<ActivityFrameProps, "children">;
}

/** Reads what the page of an activity shows; none when the person does not see it, or it is of another course. */
export async function activityData(course: string, id: string, account: string, t: Translate): Promise<ActivityData | null> {
  const listing = optional<Section[]>(`/courses/courses/${course}/sections`, []);
  const [found, module, sections, modules, types, progress, marks, values] = await Promise.all([
    optional<CourseWithOwners | null>(`/courses/courses/${course}`, null),
    optional<CourseModule | null>(`/activities/course-modules/${id}`, null),
    listing,
    listing.then(modulesOf),
    optional<ModuleType[]>("/activities/types", []),
    optional<ActivityState[]>(`/progress/courses/${course}/my-progress`, []),
    optional<Mark[]>(`/progress/courses/${course}/my-marks`, []),
    optional<ActivityValues | null>(`/activities/course-modules/${id}/effective-values/${account}`, null),
  ]);
  const at = sections.findIndex((s) => s.id === module?.section);
  if (!found || !module || at < 0) return null;
  const type = types.find((one) => one.code === module.type);
  const state = progress.find((p) => p.course_module === id)?.state ?? null;
  return {
    course: found,
    module,
    modules,
    state,
    requirements: module.available ? [] : await optional<Requirement[]>(`/activities/course-modules/${id}/requirements`, []),
    frame: {
      course: found,
      module,
      type: { name: type ? typeName(t, type) : module.type, icon: typeIcon(type) },
      section: sections[at]?.title ?? t("course.untitled", { n: at + 1 }),
      state,
      marked: module.available ? (marks.find((m) => m.course_module === id)?.marked ?? null) : null,
      values,
      ...neighbours(modules.flat(), id),
    },
  };
}

/** The names of what the conditions of an activity refer to, as far as the person sees them. */
export async function namesFor({ course, modules }: ActivityData): Promise<Names> {
  const [groups, tree] = await Promise.all([
    optional<readonly { readonly id: string; readonly name: string }[]>(`/courses/courses/${course.id}/groups`, []),
    optional<Tree>(`/records/courses/${course.id}/records`, NO_RECORDS),
  ]);
  return {
    modules: Object.fromEntries(modules.flat().map((m) => [m.id, m.title])),
    groups: Object.fromEntries(groups.map((g) => [g.id, g.name])),
    records: Object.fromEntries(tree.records.map((r) => [r.id, r.title])),
  };
}
