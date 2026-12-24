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


/** What the tabs of a category or a course read on the server: the roles given there, its permissions, its settings and what happened in it. */

import { optional } from "../../../api/server";
import type { GrantView, Me, RoleView, ScopeSetting } from "../../../api/types";
import INSTALLED from "../../../plugins/installed.generated.json";
import { accountsById, NOBODY } from "../people/by-id";
import { overridesData, type OverridesData } from "../roles/overrides-data";
import { type Asked, logData, type LogData } from "../system/log-data";
import type { ScopeTab } from "./scope-tabs";

/** The data of a tab other than the details. */
export interface ScopeData extends OverridesData {
  readonly grants: readonly GrantView[];
  readonly people: Readonly<Record<string, Me>>;
  readonly settings: readonly ScopeSetting[];
  readonly installed: Readonly<Record<string, readonly string[]>>;
  /** What happened in it, or nothing for whoever may not read it. */
  readonly log: LogData | null;
}

/** `await scopeData(campus, course.scope, "course", "roles", asked)`: only what the tab shows is read, and of what happened only what is asked in the address. */
export async function scopeData(campus: string, scope: string, kind: "category" | "course", tab: ScopeTab, asked: Asked): Promise<ScopeData> {
  const none: ScopeData = { roles: [], grants: [], people: {}, overrides: [], permissions: [], settings: [], installed: {}, log: null };
  if (tab === "settings") {
    return { ...none, settings: await optional<ScopeSetting[]>(`/settings/scopes/${scope}`, []), installed: INSTALLED };
  }
  if (tab === "activity") return { ...none, log: await logData(campus, scope, asked) };
  if (tab === "permissions") return { ...none, ...(await overridesData(scope, kind)) };
  if (tab === "roles") {
    const [roles, grants] = await Promise.all([optional<RoleView[]>(`/access/scopes/${campus}/roles`, []), optional<GrantView[]>(`/access/scopes/${scope}/grants`, [])]);
    const people = await accountsById(campus, grants.map((g) => g.principal), (address) => optional(address, NOBODY));
    return { ...none, roles, grants, people: Object.fromEntries(people) };
  }
  return none;
}
