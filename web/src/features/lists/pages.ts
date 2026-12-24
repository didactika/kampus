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

/** The pages of a list the server gives one at a time, which it is asked for by a cursor. */

/** The sizes of the pages of a long table. */
export const TABLE_SIZES = [25, 50, 100, 200] as const;

/** How many rows a page of a table has until the person asks for others. */
export const TABLE_SIZE = TABLE_SIZES[1];

/** The most rows the server gives at once. */
export const AT_ONCE = TABLE_SIZES[3];

/** What every page of a list says: how many rows the list has in all or, where the server does not count them, its own rows. */
export type ListPage = {
  /** The cursor of the next page, or nothing on the last one. */
  readonly next?: string | null;
} & ({ readonly total: number } | { readonly items: readonly unknown[] });

/** How long a list is, as far as a page of it tells. */
export interface Length {
  /** How many rows it has, or is known to have. */
  readonly total: number;
  /** Whether more follow those, how many the server does not say. */
  readonly more: boolean;
}

/** `lengthOf({ items, next }, 50)`: how long a list is, by a page and how many rows come before it. */
export function lengthOf(page: ListPage, before: number): Length {
  return "total" in page ? { total: page.total, more: false } : { total: before + page.items.length, more: Boolean(page.next) };
}

/** `askedOf(USUAL, await searchParams)`: what the address of a page asks of its list, the usual where it says nothing. */
export function askedOf<K extends string>(usual: Readonly<Record<K, string>>, params: Readonly<Record<string, string | readonly string[] | undefined>>): Readonly<Record<K, string>> {
  return Object.fromEntries(Object.entries<string>(usual).map(([name, value]) => [name, typeof params[name] === "string" ? params[name] : value])) as Record<K, string>;
}

/** Where a page of a list is read, by how many rows it holds and the cursor it follows. */
export type PageAddress = (limit: number, after?: string) => string;

/** `listAddress("/x", { search: "ada", active: undefined })(50)`: `/x?search=ada&limit=50`; what is empty is not asked. */
export function listAddress(path: string, asked: Readonly<Record<string, string | undefined>>): PageAddress {
  return (limit, after) => {
    const params = new URLSearchParams();
    for (const [name, value] of Object.entries(asked)) if (value?.trim()) params.set(name, value.trim());
    params.set("limit", String(limit));
    if (after) params.set("after", after);
    return `${path}?${params}`;
  };
}
