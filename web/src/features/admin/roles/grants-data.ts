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

/** The roles given in a place, read for its page. */

import { optional } from "../../../api/server";
import type { GrantView } from "../../../api/types";
import { GIVEN_BY_MODULES } from "./words";

/**
 * `await grantsOf(scope)`: every role given by hand there, and then the newest of those a module gave, which in a
 * course are as many as its people.
 */
export async function grantsOf(scope: string): Promise<readonly GrantView[]> {
  const read = (which: string) => optional<GrantView[]>(`/access/scopes/${scope}/grants?${which}`, []);
  const [byHand, byModules] = await Promise.all([read("by_hand=true"), read(`by_hand=false&limit=${GIVEN_BY_MODULES}`)]);
  return [...byHand, ...byModules];
}
