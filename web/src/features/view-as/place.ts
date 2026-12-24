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

/** Where what somebody sees as another role starts and ends in the pages of the client. */

import type { NamedPlace, ViewAs } from "../../api/types";

/** What the browser sees as another role now, with the course or the category it is of, when it is one of those. */
export interface Viewed {
  readonly view: ViewAs;
  readonly place: NamedPlace | null;
}

/** The page a course is seen from. */
export const courseHome = (course: string) => `/courses/${course}`;

/** The page a category is seen from: the catalogue, narrowed to it. */
export const categoryHome = (category: string) => `/courses?category=${category}`;

/** Whether a page is of what is seen as another role; a course to look up when only the course can tell. */
export type Standing = "inside" | "outside" | { readonly course: string };

/** `standingOf(viewed, "/courses/…/grades")`: a course is its pages; a category, the catalogue and its courses; the campus, every page. */
export function standingOf({ place }: Viewed, path: string): Standing {
  if (!place) return "inside";
  const course = /^\/courses\/([^/]+)/.exec(path)?.[1];
  if (place.course) return course === place.course ? "inside" : "outside";
  if (course) return { course };
  return path === "/courses" ? "inside" : "outside";
}
