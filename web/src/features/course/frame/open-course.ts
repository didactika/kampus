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

/** What is around every page of a course, read on the server: the course, where it is in the catalogue and what the person may do in it. */

import { optional } from "../../../api/server";
import type { Category, CourseWithOwners } from "../../../api/types";
import { abilitiesIn } from "../../session/abilities";

/** The most categories told above a course. */
const DEEPEST = 12;

/** The categories a course is in, from the top; those the person does not see are left out with what is above them. */
async function trailOf(category: string): Promise<readonly Pick<Category, "id" | "name">[]> {
  const trail: Pick<Category, "id" | "name">[] = [];
  let next: string | null = category;
  while (next && trail.length < DEEPEST) {
    const found: Category | null = await optional<Category | null>(`/courses/categories/${next}`, null);
    if (found) trail.unshift({ id: found.id, name: found.name });
    next = found?.parent ?? null;
  }
  return trail;
}

/** A course a person opens. */
export interface OpenCourse {
  readonly course: CourseWithOwners;
  readonly trail: readonly Pick<Category, "id" | "name">[];
  /** What the person may do in it. */
  readonly can: ReadonlySet<string>;
}

/** `await openCourse(id)`: none when it does not exist or the person does not see it. */
export async function openCourse(id: string): Promise<OpenCourse | null> {
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  if (!course) return null;
  const [trail, can] = await Promise.all([trailOf(course.category), course.enters ? abilitiesIn(course.scope) : Promise.resolve(new Set<string>())]);
  return { course, trail, can };
}
