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
 * What the person of the request may do in a scope, asked of the API at once, so a page offers only what they may do
 * without reading what each thing holds to find out. The API decides again when it is done.
 */

import { optional } from "../../api/server";
import type { PermissionInfo } from "../../api/types";

/** Whether the person has any of some permissions, by their codes. */
export type May = (...permissions: readonly string[]) => boolean;

/** `const may = await abilitiesIn(course.scope); may("records.view_all")` */
export async function abilitiesIn(scope: string): Promise<May> {
  const held = new Set((await optional<readonly PermissionInfo[]>(`/access/scopes/${scope}/abilities`, [])).map((permission) => permission.code));
  return (...permissions) => permissions.some((permission) => held.has(permission));
}
