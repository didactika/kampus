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
 * The tabs of a browser see the same as another role, since they share the session: each tells the others when that
 * starts or ends, so none goes on showing what is no longer so.
 */

/** The name of what the tabs of the campus listen to. */
const CHANNEL = "kampus-view-as";

let opened: BroadcastChannel | null = null;

/** The channel of this tab, one for as long as it is open, so it never hears itself. */
const channel = () => (opened ??= new BroadcastChannel(CHANNEL));

/** The page this tab was at when another one started or ended it. */
let found: string | null = null;

/** Tells the other tabs that what the browser sees as another role changed. */
export function tellTabs(): void {
  channel().postMessage(null);
}

/** Listens to the other tabs until what it gives is called. */
export function listenToTabs(changed: () => void): () => void {
  const heard = () => {
    found = window.location.pathname;
    changed();
  };
  channel().addEventListener("message", heard);
  return () => channel().removeEventListener("message", heard);
}

/** Whether the person is still where this tab was when another one changed what is seen, and so has gone nowhere. */
export function stayedAt(path: string): boolean {
  if (found !== path) found = null;
  return found !== null;
}
