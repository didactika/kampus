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

/** When the people of a course were last in it, asked for in lots. */

import { afterEach, describe, expect, it, vi } from "vitest";

import { lastVisits, visitAddresses } from "../../src/features/course/participants/last-visits";

afterEach(() => vi.unstubAllGlobals());

describe("the last visits to a course", () => {
  it("are asked for a hundred people at a time", () => {
    const people = Array.from({ length: 250 }, (_, i) => `p${i}`);
    const lots = visitAddresses("c1", people).map((address) => new URL(address, "https://campus.example.org").searchParams.getAll("account"));
    expect(lots.map((lot) => lot.length)).toEqual([100, 100, 50]);
    expect(lots.flat()).toEqual(people);
    expect(visitAddresses("c1", [])).toEqual([]);
  });

  it("are put together, with whom nothing is known of left out", async () => {
    const answers = [
      { since: "2030-01-01T00:00:00Z", visits: [{ account: "a", at: "2030-02-01T00:00:00Z" }] },
      { since: "2030-01-01T00:00:00Z", visits: [] },
    ];
    vi.stubGlobal("fetch", vi.fn(async () => Response.json(answers.shift())));
    const told = await lastVisits(["/one", "/two"]);
    expect(told.since).toBe("2030-01-01T00:00:00Z");
    expect([...told.at]).toEqual([["a", "2030-02-01T00:00:00Z"]]);
  });
});
