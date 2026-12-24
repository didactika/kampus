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
 * The activities shown in the content of a course, such as a label: they have no page of their own, so what lists the
 * pages of a course leaves them out, and its content shows their text in their place.
 */

import type { CourseModule } from "../../api/types";
import type { ModuleType } from "./builder/types";

/** What this needs of a type. */
type Declared = Pick<ModuleType, "code" | "features" | "settings">;

/** Whether a type is shown in the content of the course. */
export const isInline = (type: Pick<ModuleType, "features"> | undefined): boolean => type?.features.includes("inline") ?? false;

/** `inlineText(type, module)`: the text a course module shows in the content of the course, which is that of the first setting of its type with content; none for one with a page. */
export function inlineText(type: Declared | undefined, module: CourseModule): string | null {
  if (!type || !isInline(type)) return null;
  const setting = type.settings.find((one) => one.kind.type === "content");
  const text = setting ? module.settings[setting.key] : null;
  return typeof text === "string" ? text : "";
}

/** `inlineTexts(types, modules)`: the text of each course module shown in the content of the course, by its identifier. */
export function inlineTexts(types: readonly Declared[], modules: readonly (readonly CourseModule[])[]): Readonly<Record<string, string>> {
  const known = new Map(types.map((type) => [type.code, type]));
  return Object.fromEntries(modules.flat().flatMap((module) => {
    const text = inlineText(known.get(module.type), module);
    return text === null ? [] : [[module.id, text] as const];
  }));
}

/**
 * `countOf(modules, (one) => one.id in inline)`: how many activities somebody finds in a part of a course, the one figure
 * told of it everywhere: neither what is shown in its content nor what is kept out of its page counts.
 */
export function countOf(modules: readonly CourseModule[], shown: (module: CourseModule) => boolean): number {
  return modules.filter((module) => module.on_course_page && !shown(module)).length;
}

/** `withPage(types, modules)`: the course modules that have a page, section by section. */
export function withPage(types: readonly Pick<ModuleType, "code" | "features">[], modules: readonly (readonly CourseModule[])[]): CourseModule[][] {
  const inline = new Set(types.filter(isInline).map((type) => type.code));
  return modules.map((list) => list.filter((module) => !inline.has(module.type)));
}
