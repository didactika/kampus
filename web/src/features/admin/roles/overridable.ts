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

/** Which permissions a place may change for a role: only those that mean something there or below. */

import type { PermissionInfo } from "../../../api/types";

/** The kind of a place. */
export type PlaceKind = PermissionInfo["lowest_kind"];

/** How deep each kind of place is, as the server counts it. */
const DEPTH: Readonly<Record<PlaceKind, number>> = { platform: 0, tenant: 1, campus: 2, category: 3, user: 3, course: 4, section: 5, activity: 6, widget: 7 };

/** `overridable(permissions, "activity")`: the permissions that may be changed in a place of a kind. */
export function overridable(permissions: readonly PermissionInfo[], kind: PlaceKind): PermissionInfo[] {
  return permissions.filter((permission) => DEPTH[kind] <= DEPTH[permission.lowest_kind]);
}
