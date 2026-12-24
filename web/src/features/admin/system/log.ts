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

/** What the audit log is asked, in its address and to the API, and its entries with the names of who and what they tell. */

import type { AuditPage, Person, RoleView, Whereabouts } from "../../../api/types";
import { momentOf } from "../../../i18n/moments";
import { listAddress, type PageAddress } from "../../lists/pages";
import { accountsById, NOBODY } from "../people/by-id";

/** What the log is asked when nobody asks anything: everything. */
export const EVERYTHING = { type: "", person: "", from: "", until: "" } as const;

/** What the log may be asked, by its parameter in the address. */
export type LogAsked = Readonly<Record<keyof typeof EVERYTHING, string>>;

/** The first moment of a day of the reader, or of the day after. */
function midnight(day: string, timeZone: string, after = false): string | undefined {
  const at = Date.parse(`${day}T00:00:00Z`);
  if (Number.isNaN(at)) return undefined;
  return momentOf(new Date(after ? at + 86_400_000 : at).toISOString().slice(0, 16), timeZone) ?? undefined;
}

/** `logAddress(scope, asked, "Europe/Madrid")(50)`: where the first page of the log is read; the days asked for are those of the reader. */
export function logAddress(scope: string, { type, person, from, until }: LogAsked, timeZone: string): PageAddress {
  const asked = { code: type, person, from: midnight(from, timeZone), until: midnight(until, timeZone, true) };
  return listAddress(`/events/scopes/${scope}/audit`, asked);
}

/** A page of the log, with the people, the places and the roles its entries tell. */
export interface LogPage extends AuditPage {
  readonly people: Readonly<Record<string, Person>>;
  readonly places: Readonly<Record<string, Whereabouts>>;
  readonly roles: Readonly<Record<string, RoleView>>;
}

/** Asks the API for a part the person may not see, which is then the fallback. */
export type Ask = <T>(path: string, fallback: T) => Promise<T>;

/** `await withNames(campus, scope, page, optional)`: a page of the log of a scope with the names of those who did what it tells, of those it was done to, of the roles it names and of the courses and categories it happened in, of what the reader may see. */
export async function withNames(campus: string, scope: string, page: AuditPage, ask: Ask): Promise<LogPage> {
  const told = (ids: readonly (string | null | undefined)[]) => [...new Set(ids.filter((id): id is string => Boolean(id)))];
  const scopes = told(page.items.map((entry) => entry.scope));
  const [people, places, roles] = await Promise.all([
    accountsById(campus, told(page.items.flatMap((entry) => [entry.actor, entry.subject, entry.object])), (address) => ask(address, NOBODY)),
    scopes.length ? ask<readonly Whereabouts[]>(`/courses/whereabouts?scopes=${scopes.join(",")}`, []) : [],
    page.items.some((entry) => entry.involved["role"]) ? ask<readonly RoleView[]>(`/access/scopes/${scope}/roles`, []) : [],
  ]);
  return { ...page, people: Object.fromEntries(people), places: Object.fromEntries(places.map((place) => [place.scope, place])), roles: Object.fromEntries(roles.map((role) => [role.id, role])) };
}
