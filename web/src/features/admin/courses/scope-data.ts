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


/** What the tabs of a category or a course read on the server: the roles given there, its permissions and its settings. */

import { optional } from "../../../api/server";
import type { GrantView, Me, PermissionInfo, RoleView, ScopeSetting } from "../../../api/types";
import { OUTLINES } from "../../../plugins/outlines.generated";
import { WIDGETS } from "../../../plugins/widgets.generated";
import type { OverrideView } from "../roles/ScopeOverrides";
import type { ScopeTab } from "./scope-tabs";

/** How many accounts are asked for by id at once. */
const BY_IDS = 200;

/** The data of a tab other than the details. */
export interface ScopeData {
  readonly roles: readonly RoleView[];
  readonly grants: readonly GrantView[];
  readonly people: Readonly<Record<string, Me>>;
  readonly overrides: readonly OverrideView[];
  readonly permissions: readonly PermissionInfo[];
  readonly settings: readonly ScopeSetting[];
  readonly installed: Readonly<Record<string, readonly string[]>>;
}

/** `await scopeData(campus, course, "roles")`: only what the tab shows is read. */
export async function scopeData(campus: string, scope: string, tab: ScopeTab): Promise<ScopeData> {
  const none: ScopeData = { roles: [], grants: [], people: {}, overrides: [], permissions: [], settings: [], installed: {} };
  if (tab === "settings") {
    return { ...none, settings: await optional<ScopeSetting[]>(`/settings/scopes/${scope}`, []), installed: { outline: Object.keys(OUTLINES), widget: Object.keys(WIDGETS) } };
  }
  if (tab === "permissions") {
    const [roles, overrides, permissions] = await Promise.all([
      optional<RoleView[]>(`/access/scopes/${campus}/roles`, []),
      optional<OverrideView[]>(`/access/scopes/${scope}/overrides`, []),
      optional<PermissionInfo[]>(`/access/scopes/${campus}/permissions`, []),
    ]);
    return { ...none, roles, overrides, permissions };
  }
  if (tab === "roles") {
    const [roles, grants] = await Promise.all([optional<RoleView[]>(`/access/scopes/${campus}/roles`, []), optional<GrantView[]>(`/access/scopes/${scope}/grants`, [])]);
    const ids = [...new Set(grants.map((g) => g.principal))];
    const pages = await Promise.all(
      Array.from({ length: Math.ceil(ids.length / BY_IDS) }, (_, i) =>
        optional<{ readonly items: readonly Me[] }>(`/identity/campuses/${campus}/accounts?limit=${BY_IDS}&ids=${ids.slice(i * BY_IDS, (i + 1) * BY_IDS).join(",")}`, { items: [] }),
      ),
    );
    return { ...none, roles, grants, people: Object.fromEntries(pages.flatMap((page) => page.items).map((person) => [person.id, person])) };
  }
  return none;
}
