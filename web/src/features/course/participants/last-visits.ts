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

/** When each of some people was last in a course, asked for as many at a time as the server tells at once. */

import { browserApi } from "../../../api/browser";

/** The last visits of some people. */
export interface LastVisits {
  /** Since when visits are counted: of whoever is not here, nothing is known before it. */
  readonly since: string;
  readonly visits: readonly { readonly account: string; readonly at: string }[];
}

/** The most people asked for at once. */
const AT_ONCE = 100;

/** Where the last visits of some people are read: an address for each lot of them. */
export function visitAddresses(course: string, accounts: readonly string[]): string[] {
  const lots = Array.from({ length: Math.ceil(accounts.length / AT_ONCE) }, (_, lot) => accounts.slice(lot * AT_ONCE, (lot + 1) * AT_ONCE));
  return lots.map((lot) => `/activities/courses/${course}/last-visits?${new URLSearchParams(lot.map((account) => ["account", account])).toString()}`);
}

/** `await lastVisits(addresses)`: when each was last in, by account, and since when visits are counted. */
export async function lastVisits(addresses: readonly string[]): Promise<{ readonly since: string; readonly at: ReadonlyMap<string, string> }> {
  const told = await Promise.all(addresses.map((address) => browserApi<LastVisits>(address)));
  return { since: told[0]?.since ?? "", at: new Map(told.flatMap((lot) => lot.visits.map(({ account, at }) => [account, at] as const))) };
}
