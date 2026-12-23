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

/** How far a person has gone through some activities: only those that ask for something can be done, so only they count. */

import type { ActivityState, CourseModule } from "../../api/types";
import { isDone } from "./activity-look";

/** How many of the activities that count are done. */
export interface Advance {
  readonly done: number;
  readonly total: number;
}

/** `advanceOf(modules, course.progress, course.tracked)` */
export function advanceOf(modules: readonly CourseModule[], progress: readonly ActivityState[], tracked: readonly string[]): Advance {
  const counts = new Set(tracked);
  const done = new Set(progress.filter((p) => isDone(p.state)).map((p) => p.course_module));
  const counted = modules.filter((m) => counts.has(m.id));
  return { done: counted.filter((m) => done.has(m.id)).length, total: counted.length };
}
