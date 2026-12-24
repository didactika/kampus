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

/** The accounts of the campus behind some ids, such as the holders of a role, asked for together rather than one by one. */

import type { Person } from "../../../api/types";

/** How many accounts are asked for by id at once. */
const BY_IDS = 200;

/**
 * `await accountsById(campus, ids, (address) => optional(address, NOBODY))`: the accounts by id; one that is not there,
 * or that the person may not see, is left out. `read` asks the API, from the server or from the browser.
 */
export async function accountsById(campus: string, ids: readonly string[], read: (address: string) => Promise<{ readonly items: readonly Person[] }>): Promise<ReadonlyMap<string, Person>> {
  const wanted = [...new Set(ids)];
  const pages = await Promise.all(
    Array.from({ length: Math.ceil(wanted.length / BY_IDS) }, (_, i) => read(`/users/campuses/${campus}/accounts?limit=${BY_IDS}&ids=${wanted.slice(i * BY_IDS, (i + 1) * BY_IDS).join(",")}`)),
  );
  return new Map(pages.flatMap((page) => page.items).map((account) => [account.id, account]));
}

/** What is read of accounts the person may not see. */
export const NOBODY: { readonly items: readonly Person[] } = { items: [] };
