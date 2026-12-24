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

/** What the permissions changed in a place need, read on the server for whoever may review the access of that place. */

import { optional } from "../../../api/server";
import type { PermissionInfo, RoleView } from "../../../api/types";
import { overridable, type PlaceKind } from "./overridable";
import type { OverrideView } from "./ScopeOverrides";

/** The permissions changed in a place, with the roles and the permissions it may change. */
export interface OverridesData {
  readonly overrides: readonly OverrideView[];
  readonly roles: readonly RoleView[];
  readonly permissions: readonly PermissionInfo[];
}

/** `await overridesData(course.scope, "course")` */
export async function overridesData(scope: string, kind: PlaceKind): Promise<OverridesData> {
  const [roles, overrides, permissions] = await Promise.all([
    optional<RoleView[]>(`/access/scopes/${scope}/roles`, []),
    optional<OverrideView[]>(`/access/scopes/${scope}/overrides`, []),
    optional<PermissionInfo[]>(`/access/scopes/${scope}/permissions`, []),
  ]);
  return { roles, overrides, permissions: overridable(permissions, kind) };
}
