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

/** What is asked of a list, written in an address and read from it, on the server and in the browser. */

/** `written("tab=people&q=ada", { q: "", status: "all" }, { q: "lin", status: "all" })`: an address with some values, leaving out the usual ones and keeping its other parameters. */
export function written<K extends string>(address: string, usual: Readonly<Record<K, string>>, values: Readonly<Record<K, string>>): string {
  const params = new URLSearchParams(address);
  for (const name of Object.keys(usual) as K[]) {
    if (values[name] === usual[name]) params.delete(name);
    else params.set(name, values[name]);
  }
  return params.toString();
}

/** `readFrom("q=ada", { q: "", status: "all" })`: the values of an address, the usual ones where it says none. */
export function readFrom<K extends string>(address: string, usual: Readonly<Record<K, string>>): Record<K, string> {
  const params = new URLSearchParams(address);
  return Object.fromEntries((Object.keys(usual) as K[]).map((name) => [name, params.get(name) ?? usual[name]])) as Record<K, string>;
}

/** `askedOf(USUAL, await searchParams)`: what the address of a page asks of its list, the usual where it says nothing. */
export function askedOf<K extends string>(usual: Readonly<Record<K, string>>, params: Readonly<Record<string, string | readonly string[] | undefined>>): Readonly<Record<K, string>> {
  return Object.fromEntries(Object.entries<string>(usual).map(([name, value]) => [name, typeof params[name] === "string" ? params[name] : value])) as Record<K, string>;
}
