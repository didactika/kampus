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

/** The activities a person goes through one after another: those listed on the course page that they may open. */

import type { CourseModule } from "../../../api/types";

/** An activity beside another. */
export interface Neighbour {
  readonly id: string;
  readonly title: string;
}

/** `neighbours(modules, id)`: the activities before and after one, in the order of the course. */
export function neighbours(modules: readonly CourseModule[], id: string): { readonly previous: Neighbour | null; readonly next: Neighbour | null } {
  const at = modules.findIndex((m) => m.id === id);
  if (at < 0) return { previous: null, next: null };
  const opens = (m: CourseModule) => m.on_course_page && m.available;
  const named = (m: CourseModule | undefined) => (m ? { id: m.id, title: m.title } : null);
  return { previous: named(modules.slice(0, at).findLast(opens)), next: named(modules.slice(at + 1).find(opens)) };
}
