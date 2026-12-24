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

/** The address a request comes from, told to the API whatever the browser says of it. */

import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { expect, it } from "vitest";

import { forwarded } from "../../scripts/peer-address";

it("ends with the address of the connection, whatever was told before", () => {
  expect(forwarded(undefined, "203.0.113.9")).toBe("203.0.113.9");
  expect(forwarded("198.51.100.7", "::ffff:10.0.0.2")).toBe("198.51.100.7, 10.0.0.2");
  expect(forwarded(["198.51.100.7", "192.0.2.1"], "2001:db8::1")).toBe("198.51.100.7, 192.0.2.1, 2001:db8::1");
  expect(forwarded("198.51.100.7", undefined)).toBe("198.51.100.7");
  expect(forwarded(undefined, undefined)).toBeUndefined();
});

it("is there when a server of the process answers", async () => {
  const server = createServer((request, response) => response.end(String(request.headers["x-forwarded-for"])));
  await new Promise<void>((listening) => server.listen(0, "127.0.0.1", listening));
  try {
    const { port } = server.address() as AddressInfo;
    const answer = await fetch(`http://127.0.0.1:${port}/`, { headers: { "X-Forwarded-For": "198.51.100.7" } });
    expect(await answer.text()).toBe("198.51.100.7, 127.0.0.1");
  } finally {
    server.close();
  }
});
