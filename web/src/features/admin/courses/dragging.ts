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

/** What is dragged onto the tree of categories, a course or another category, in the data of its drag. */

import type { Moved } from "./MoveDialog";

/** The kinds of what is dragged in the tree. */
export const DRAGGED = { course: "application/x-kampus-course", category: "application/x-kampus-category" } as const;

/** What is dragged: a course or a category, at the version the page shows. */
export interface Dragged extends Moved {
  readonly kind: "course" | "category";
}

/** Puts what is dragged in the data of its drag. */
export function drag(data: DataTransfer, kind: Dragged["kind"], { id, version }: Moved): void {
  data.setData(DRAGGED[kind], JSON.stringify({ id, version }));
  data.effectAllowed = "move";
}

/** What was dragged, from the data of a drag. */
export function draggedOf(data: DataTransfer): Dragged | null {
  for (const kind of ["course", "category"] as const) {
    const held = data.getData(DRAGGED[kind]);
    if (held) return { kind, ...(JSON.parse(held) as Moved) };
  }
  return null;
}
