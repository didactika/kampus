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
 * What someone is changing of a role before saving it: its name, where it is assigned, whom it may act on and the value
 * it gives each permission. Only what differs from the role as it was read is sent, all of it in one request.
 */

import type { RoleView } from "../../../api/types";
import type { Choice } from "./words";

/** The kinds of place a role may be assigned in, in the order they are offered. */
export const PLACES = ["campus", "category", "course", "section", "user"] as const;

/** What a role may do with another one. */
export const DEALINGS = ["grant", "override", "view_as"] as const;

/** A kind of what a role may do with another one. */
export type Dealing = (typeof DEALINGS)[number];

/** What the API is asked to change of a role; what is absent stays. */
export interface RoleChange {
  short_name?: string;
  kinds?: string[];
  allowances?: Record<Dealing, string[]>;
  values?: Record<string, Exclude<Choice, "none"> | null>;
}

/** What is being changed of a role; what is absent stays. */
export interface RoleDraft {
  readonly name?: string;
  readonly kinds?: readonly string[];
  readonly allowances?: Partial<Readonly<Record<Dealing, readonly string[]>>>;
  readonly values: ReadonlyMap<string, Choice>;
}

/** Nothing is being changed. */
export const UNTOUCHED: RoleDraft = { values: new Map() };

/** Whether two lists hold the same, in any order. */
const same = (a: readonly string[], b: readonly string[]) => a.length === b.length && [...a].sort().join() === [...b].sort().join();

/** `valueIn(role, draft, "access.review")`: the value a permission shows: the one being chosen, or the one of the role. */
export const valueIn = (role: RoleView, draft: RoleDraft, code: string): Choice => draft.values.get(code) ?? (role.values[code] as Choice | undefined) ?? "none";

/** `rolesIn(role, draft, "grant")`: the roles it may act on in a way, as they show. */
export const rolesIn = (role: RoleView, draft: RoleDraft, dealing: Dealing): readonly string[] => draft.allowances?.[dealing] ?? role.allowances[dealing] ?? [];

/**
 * `changeOf(role, "Tutor", draft)`: what to ask the API to change of a role, whose name reads `shown`, and how many
 * things it is.
 */
export function changeOf(role: RoleView, shown: string, draft: RoleDraft): { readonly change: RoleChange; readonly count: number } {
  const change: RoleChange = {};
  let count = 0;
  const name = draft.name?.trim();
  if (name !== undefined && name !== shown) {
    change.short_name = name;
    count += 1;
  }
  if (draft.kinds && !same(draft.kinds, role.kinds)) {
    change.kinds = [...draft.kinds];
    count += 1;
  }
  const dealings = DEALINGS.filter((dealing) => !same(rolesIn(role, draft, dealing), role.allowances[dealing] ?? []));
  if (dealings.length) {
    change.allowances = { grant: [...rolesIn(role, draft, "grant")], override: [...rolesIn(role, draft, "override")], view_as: [...rolesIn(role, draft, "view_as")] };
    count += dealings.length;
  }
  const values = [...draft.values].filter(([code, value]) => value !== valueIn(role, UNTOUCHED, code));
  if (values.length) {
    change.values = Object.fromEntries(values.map(([code, value]) => [code, value === "none" ? null : value]));
    count += values.length;
  }
  return { change, count };
}
