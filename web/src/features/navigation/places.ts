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
 * The places of the main navigation: the ones a campus has until it sets a menu of its own, their icons, and which one
 * holds the page shown. Messages, notifications and what belongs to the person are not among them: they have their
 * place on the bar and in the menu of the account.
 */

import type { MenuItem } from "../../api/types";

/** A place every campus has, with the text that names it. */
export interface UsualPlace {
  readonly href: string;
  readonly name: string;
}

/** Where the courses of a person are. */
export const MY_COURSES = "/my-courses";

/** The places of a campus that set no menu. */
export const USUAL_PLACES: readonly UsualPlace[] = [
  { href: "/", name: "nav.home" },
  { href: MY_COURSES, name: "nav.mycourses" },
  { href: "/courses", name: "nav.catalogue" },
];

/** The icons of the places the client has, by the start of their address; the first that matches wins. */
const ICONS: readonly (readonly [RegExp, string])[] = [
  [/^https?:\/\//, "open_in_new"],
  [/^\/$/, "home"],
  [/^\/my-courses/, "school"],
  [/^\/courses/, "menu_book"],
  [/^\/my-grades/, "grading"],
  [/^\/calendar/, "calendar_month"],
  [/^\/messages/, "forum"],
  [/^\/notifications/, "notifications"],
  [/^\/admin/, "settings"],
];

/** The icon of a place by where it leads. */
export function iconOf(target: string): string {
  return ICONS.find(([pattern]) => pattern.test(target))?.[1] ?? "arrow_forward";
}

/** Whether a place holds a page: the page itself and those under it. */
export function holds(href: string, path: string): boolean {
  return href === "/" ? path === "/" : path === href || path.startsWith(`${href}/`);
}

/**
 * The place the page shown belongs to, among those of the navigation: the nearest one that holds it. A course is reached
 * from the courses of the person, so it belongs there when the navigation has them.
 */
export function placeOf(path: string, places: readonly string[]): string | null {
  if (/^\/courses\/./.test(path) && places.includes(MY_COURSES)) return MY_COURSES;
  return places.filter((href) => holds(href, path)).sort((a, b) => b.length - a.length)[0] ?? null;
}

/** The usual places as items of a menu, named in each language, for a campus that starts its own from them. */
export function usualMenu(languages: readonly string[], text: (language: string, name: string) => string): MenuItem[] {
  return USUAL_PLACES.map(({ href, name }) => {
    const labels = Object.fromEntries(languages.map((language) => [language, text(language, name)]));
    return { label: Object.values(labels)[0] ?? "", labels, target: href, permission: null, children: [] };
  });
}
