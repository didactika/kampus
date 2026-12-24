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

/** What the first page of a course and its activities share: the index of the course beside them, for whoever enters it. */

import type { ReactNode } from "react";

import { optional } from "../../../../../api/server";
import type { ActivityState, CourseWithOwners, Section } from "../../../../../api/types";
import type { ModuleType } from "../../../../../features/course/builder/types";
import { modulesOf } from "../../../../../features/course/course-data";
import { CourseIndex } from "../../../../../features/course/frame/CourseIndex";
import { indexOf } from "../../../../../features/course/frame/index-data";

/** The props of the layout. */
interface ReadingLayoutProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly children: ReactNode;
}

/** A page of the content of a course beside its index. */
export default async function ReadingLayout({ params, children }: ReadingLayoutProps) {
  const { id } = await params;
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  if (!course?.enters) return children;
  const listing = optional<Section[]>(`/courses/courses/${id}/sections`, []);
  const [sections, modules, progress, rules, types] = await Promise.all([
    listing,
    listing.then((all) => modulesOf(id, all)),
    optional<ActivityState[]>(`/progress/courses/${id}/my-progress`, []),
    optional<readonly { readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []),
    optional<ModuleType[]>("/activities/types", []),
  ]);
  return (
    <CourseIndex course={id} sections={indexOf(sections, modules, progress, rules.map((rule) => rule.course_module), types)}>
      {children}
    </CourseIndex>
  );
}
