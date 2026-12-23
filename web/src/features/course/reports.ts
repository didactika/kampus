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

"use client";

/** What the reports of the people of a course are asked, in their addresses and to the API. */

import { listAddress, type PageAddress } from "../lists/pages";

/** Who a report shows: those who take part, those who left and keep what they did, or everyone. */
export const WHO = ["active", "left", "all"] as const;

/** What the report of the grades shows when nobody asks anything. */
export const GRADED = { q: "", who: "active" } as const;

/** What the report of the progress shows when nobody asks anything. */
export const FOLLOWED = { q: "", who: "active", state: "all" } as const;

/** Whether only those who take part are asked for, only those who left, or nothing for everyone. */
const activeOf = (who: string) => (who === "all" ? undefined : String(who !== "left"));

/** Where the pages of the report of the grades of a course are read. */
export function gradesAddress(course: string, { q, who }: Readonly<Record<keyof typeof GRADED, string>>): PageAddress {
  return listAddress(`/records/courses/${course}/grader-report`, { search: q, active: activeOf(who) });
}

/** Where the pages of the report of the progress of a course are read. */
export function progressAddress(course: string, { q, who, state }: Readonly<Record<keyof typeof FOLLOWED, string>>): PageAddress {
  return listAddress(`/progress/courses/${course}/progress-report`, { search: q, active: activeOf(who), completed: state === "all" ? undefined : String(state === "completed") });
}

/** `askedOf(GRADED, await searchParams)`: what the address of a page asks, the usual where it says nothing. */
export function askedOf<K extends string>(usual: Readonly<Record<K, string>>, params: Readonly<Record<string, string | string[] | undefined>>): Readonly<Record<K, string>> {
  return Object.fromEntries(Object.entries<string>(usual).map(([name, value]) => [name, typeof params[name] === "string" ? params[name] : value])) as Record<K, string>;
}
