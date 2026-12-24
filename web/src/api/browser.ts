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
 * The API as the browser asks it: through the same origin, with the session cookie, and with the header that tells
 * the API a change comes from its own client.
 */

import { asking } from "./problem";

/** Asks the API from the browser; a body that is a file goes as it is. */
export function browserApi<T>(path: string, init: { method?: string; body?: unknown; headers?: Readonly<Record<string, string>> } = {}): Promise<T> {
  const method = init.method ?? "GET";
  const headers: Record<string, string> = { Accept: "application/json", ...init.headers };
  if (method !== "GET") headers["X-Kampus"] = "1";
  const file = init.body instanceof Blob ? init.body : undefined;
  if (init.body !== undefined) headers["Content-Type"] = file ? "application/octet-stream" : "application/json";
  return asking<T>(() =>
    fetch(`/api/v1${path}`, {
      method,
      headers,
      credentials: "same-origin",
      body: file ?? (init.body === undefined ? undefined : JSON.stringify(init.body)),
    }),
  );
}

/** `versioned(3)`: the header that makes a change refused when what it changes is no longer the version read. */
export const versioned = (version: number): Readonly<Record<string, string>> => ({ "If-Match": `"${version}"` });
