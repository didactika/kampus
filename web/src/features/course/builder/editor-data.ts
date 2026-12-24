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

/** What editing a course needs besides the course itself: the types to add, and what a condition may refer to. */

import { optional } from "../../../api/server";
import type { Tree } from "../../../api/types";
import { NO_RECORDS } from "../course-data";
import type { ModuleType } from "./types";

/** What is read for the editors of a course. */
export interface EditorData {
  readonly types: readonly ModuleType[];
  readonly groups: readonly { readonly id: string; readonly name: string }[];
  readonly records: readonly { readonly id: string; readonly title: string }[];
}

/** `await editorData(course.id)` */
export async function editorData(course: string): Promise<EditorData> {
  const [types, groups, tree] = await Promise.all([
    optional<ModuleType[]>("/activities/types", []),
    optional<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${course}/groups`, []),
    optional<Tree>(`/records/courses/${course}/records`, NO_RECORDS),
  ]);
  return { types, groups: groups.map(({ id, name }) => ({ id, name })), records: tree.records.map(({ id, title }) => ({ id, title })) };
}
