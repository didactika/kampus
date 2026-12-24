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

/** A connection to the campus that a test can cut, as a train entering a tunnel does. */

import net from "node:net";

/** The way to the campus through a connection that can be cut. */
export interface Tunnel {
  /** The address to open the campus at. */
  readonly address: string;
  /**
   * Cuts the connection as soon as one request has sent so many bytes, and gives it back a while later, in
   * milliseconds; it resolves once it is back.
   */
  readonly cutAfter: (bytes: number, back: number) => Promise<void>;
  readonly close: () => Promise<unknown>;
}

/** Opens a way to an address through a connection that can be cut. */
export async function tunnelTo(address: string): Promise<Tunnel> {
  const { hostname, port } = new URL(address);
  const open = new Set<net.Socket>();
  let cut = false;
  let most = Infinity;
  let passed = () => {};
  const server = net.createServer((near) => {
    if (cut) {
      near.destroy();
      return;
    }
    const far = net.connect(Number(port || 80), hostname);
    let sent = 0;
    for (const socket of [near, far]) {
      open.add(socket);
      socket.on("close", () => {
        open.delete(socket);
        near.destroy();
        far.destroy();
      });
      // What a cut leaves unsent is the matter of whoever was sending it.
      socket.on("error", () => {});
    }
    near.on("data", (chunk: Buffer) => {
      sent += chunk.length;
      if (sent > most) passed();
    });
    near.pipe(far);
    far.pipe(near);
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const drop = () => open.forEach((socket) => socket.destroy());
  return {
    address: `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`,
    cutAfter: (bytes, back) =>
      new Promise((resolve) => {
        most = bytes;
        passed = () => {
          most = Infinity;
          cut = true;
          drop();
          setTimeout(() => {
            cut = false;
            resolve();
          }, back);
        };
      }),
    close: () => {
      drop();
      return new Promise((resolve) => server.close(resolve));
    },
  };
}
