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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The plugins of the campus as the server of the client reads them: all at once, since there are never many. */

import { optional } from "../../../api/server";
import type { PluginInfo, PluginPage } from "../../../api/types";
import { AT_ONCE, listAddress } from "../../lists/pages";

/** The most pages read, so a server that answers the same page again never keeps the client reading. */
const PAGES = 20;

/** Every plugin of the campus, those it was built with and those installed; null for whoever does not manage them in every campus. */
export async function everyPlugin(): Promise<readonly PluginInfo[] | null> {
  const address = listAddress("/plugins/installations", {});
  const found: PluginInfo[] = [];
  let after: string | undefined;
  for (let page = 0; page < PAGES; page += 1) {
    const read = await optional<PluginPage | null>(address(AT_ONCE, after), null);
    if (!read) return null;
    found.push(...read.items);
    if (!read.next) break;
    after = read.next;
  }
  return found;
}
