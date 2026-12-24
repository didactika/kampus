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

/** What runs before every page tells it. */

import { NextRequest } from "next/server";
import { describe, expect, it } from "vitest";

import { PAGE_PATH } from "../../src/i18n/page-path";
import { proxy } from "../../src/proxy";

/** What the page of an address is told, by header. */
const told = (headers: Record<string, string>) => {
  const answer = proxy(new NextRequest("http://example.org/courses/7?tab=people", { headers }));
  return { path: answer.headers.get(`x-middleware-request-${PAGE_PATH}`), policy: answer.headers.get("content-security-policy") };
};

describe("what runs before a page", () => {
  it("tells its path, whatever the browser says, and its policy", () => {
    const { path, policy } = told({ [PAGE_PATH]: "/courses/8" });
    expect(path).toBe("/courses/7");
    expect(policy).toContain("nonce-");
  });

  it("tells its path to a page read ahead, which paints nothing and needs no policy", () => {
    expect(told({ "next-router-prefetch": "1" })).toEqual({ path: "/courses/7", policy: null });
  });
});
