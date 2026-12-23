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

/** What the list of accounts of the campus is asked, in its address and to the API. */

/** What the list is asked when nobody asks anything: every account. */
export const EVERYONE = { q: "", status: "all", kind: "all" } as const;

/** What the list may be asked, by its parameter in the address. */
export type AccountsAsked = Readonly<Record<keyof typeof EVERYONE, string>>;

/** How many accounts a page holds. */
export const PAGE = 25;

/** `accountsAddress(campus, asked)`: where the first page of the accounts asked for is read, or the page after a cursor. */
export function accountsAddress(campus: string, { q, status, kind }: AccountsAsked, after?: string): string {
  const params = new URLSearchParams({ limit: String(PAGE) });
  if (q.trim()) params.set("q", q.trim());
  if (status !== EVERYONE.status) params.set("status", status);
  if (kind !== EVERYONE.kind) params.set("kind", kind);
  if (after) params.set("after", after);
  return `/identity/campuses/${campus}/accounts?${params}`;
}
