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

/** How often a task is done, between the rule the server keeps and the words of people. */

import { describe, expect, it } from "vitest";

import { cronOf, repeatsOf, weekdayName } from "../../src/features/admin/system/cadence";

describe("how often a task is done", () => {
  it("is told as people say it", () => {
    expect(repeatsOf("* * * * *")).toMatchObject({ cadence: "minutes", every: "1" });
    expect(repeatsOf("*/15 * * * *")).toMatchObject({ cadence: "minutes", every: "15" });
    expect(repeatsOf("5 * * * *")).toMatchObject({ cadence: "hourly", minute: "5" });
    expect(repeatsOf("30 3 * * *")).toMatchObject({ cadence: "daily", time: "03:30" });
    expect(repeatsOf("40 2 * * 7")).toMatchObject({ cadence: "weekly", time: "02:40", weekday: "0" });
  });

  it("keeps as it is written what none of the usual ways tells", () => {
    for (const rule of ["0 6 1 * *", "*/7 * * * *", "0,30 * * * *", "0 3 * * 1-5", "0 */2 * * *", "every day"]) {
      const repeats = repeatsOf(rule);
      expect(repeats, rule).toMatchObject({ cadence: "custom", rule });
      expect(cronOf(repeats)).toBe(rule);
    }
  });

  it("comes back to the same rule", () => {
    for (const rule of ["* * * * *", "*/20 * * * *", "0 * * * *", "30 3 * * *", "15 22 * * 1"]) expect(cronOf(repeatsOf(rule))).toBe(rule);
  });

  it("is no rule until what it needs is filled in", () => {
    const usual = repeatsOf("30 3 * * *");
    expect(cronOf({ ...usual, time: "" })).toBeNull();
    expect(cronOf({ ...usual, cadence: "hourly", minute: "" })).toBeNull();
    expect(cronOf({ ...usual, cadence: "hourly", minute: "60" })).toBeNull();
    expect(cronOf({ ...usual, cadence: "custom", rule: " " })).toBeNull();
  });

  it("names the days of the week", () => {
    expect(["0", "1", "6"].map((day) => weekdayName("en", day))).toEqual(["Sunday", "Monday", "Saturday"]);
  });
});
