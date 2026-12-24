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

/** What the index of a course tells: its sections and their activities, as the person has them. */

import type { ActivityState, CourseModule, Section } from "../../../api/types";
import { type ModuleType, typeIcon } from "../builder/types";

/** An activity in the index. */
export interface IndexedActivity {
  readonly id: string;
  readonly title: string;
  /** The icon of its type. */
  readonly icon: string;
  /** Whether the person may open it. */
  readonly available: boolean;
  /** Whether it is hidden from the participants. */
  readonly hidden: boolean;
  /** The state of the person on it; none for one that asks for nothing to be done. */
  readonly state: ActivityState["state"] | null;
}

/** A section in the index. */
export interface IndexedSection {
  readonly id: string;
  readonly title: string | null;
  /** How deep it is, from the top of the course. */
  readonly depth: number;
  readonly activities: readonly IndexedActivity[];
}

/** `indexOf(sections, modules, progress, tracked, types)`: `modules` in the order of the sections, those out of the page of the course left out. */
export function indexOf(sections: readonly Section[], modules: readonly (readonly CourseModule[])[], progress: readonly ActivityState[], tracked: readonly string[], types: readonly ModuleType[]): readonly IndexedSection[] {
  const counts = new Set(tracked);
  const states = new Map(progress.map((one) => [one.course_module, one.state]));
  const icons = new Map(types.map((type) => [type.code, typeIcon(type)]));
  const depths = new Map<string, number>();
  return sections.map((section, at) => {
    const depth = section.parent ? (depths.get(section.parent) ?? 0) + 1 : 0;
    depths.set(section.id, depth);
    return {
      id: section.id,
      title: section.title,
      depth,
      activities: (modules[at] ?? [])
        .filter((module) => module.on_course_page)
        .map(({ id, title, type, available, visibility }) => ({ id, title, icon: icons.get(type) ?? typeIcon(undefined), available, hidden: visibility.mode === "hidden", state: counts.has(id) ? (states.get(id) ?? "not_started") : null })),
    };
  });
}
