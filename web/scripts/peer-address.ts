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
 * Adds to `X-Forwarded-For` the address each request comes from, as every proxy does, before the server of Next reads
 * it. Next keeps the header a browser sends as it is, so anyone could say they come from another address; with the one
 * of the connection at its end, the API reads it from the right and stops at the first address it does not trust. The
 * image starts the server with it: `node --import ./web/scripts/peer-address.ts web/server.js`.
 */

import { type IncomingMessage, Server } from "node:http";

/** `forwarded("203.0.113.9", "::ffff:10.0.0.2")`: `203.0.113.9, 10.0.0.2`, the addresses told and the one it comes from. */
export function forwarded(told: string | readonly string[] | undefined, peer: string | undefined): string | undefined {
  const known = [told ?? []].flat().filter(Boolean);
  // An IPv4 connection to a server that listens on IPv6 too is told as an IPv6 address that holds it.
  const from = peer?.replace(/^::ffff:(?=\d+\.)/i, "");
  return [...known, ...(from ? [from] : [])].join(", ") || undefined;
}

const emit = Server.prototype.emit;

Server.prototype.emit = function (this: Server, event: string | symbol, ...given: unknown[]): boolean {
  if (event === "request" || event === "upgrade") {
    const { headers, socket } = given[0] as IncomingMessage;
    const from = forwarded(headers["x-forwarded-for"], socket.remoteAddress);
    if (from) headers["x-forwarded-for"] = from;
  }
  return (emit as (this: Server, event: string | symbol, ...given: unknown[]) => boolean).call(this, event, ...given);
} as typeof emit;
