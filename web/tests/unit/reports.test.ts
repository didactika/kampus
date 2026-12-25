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

/** What a report is narrowed by, in its address and to the API. */

import { describe, expect, it } from "vitest";

import { choicesOf, daysOf, reportAddress, rowsOf, textOfReport, usualOf, waits } from "../../src/features/reports/asked";
import type { Report } from "../../src/features/reports/types";

/** A report with the filters given. */
const report = (filters: Report["filters"]): Report => ({ code: "library.lent", text: "library.report.lent", icon: "school", place: "course", filters, columns: [], writes_to: false });

const LENT = report([{ kind: "days", min: 1, max: 90, default: 10 }, { kind: "search" }, { kind: "activity", required: true }]);

describe("a report", () => {
  it("is asked what it is narrowed by, and nothing else an address says", () => {
    const asked = { ...usualOf(LENT), search: " ada ", group: "g", show: "x", activity: "a" };
    expect(reportAddress("s", LENT, asked)(50)).toBe("/reports/scopes/s/reports/library.lent?search=ada&days=10&activity=a&limit=50");
    expect(choicesOf(LENT, asked)).toEqual({ search: " ada ", activity: "a", days: 10 });
  });

  it("waits for the activity it is about, when it needs one", () => {
    expect(waits(LENT, usualOf(LENT))).toBe(true);
    expect(waits(LENT, { ...usualOf(LENT), activity: "a" })).toBe(false);
    expect(waits(report([{ kind: "activity", required: false }]), usualOf(LENT))).toBe(false);
  });

  it("offers the days it takes, with its own and the one asked for", () => {
    expect(daysOf({ kind: "days", min: 2, max: 30, default: 10 }, "5")).toEqual([3, 5, 7, 10, 14, 30]);
    expect(daysOf({ kind: "days", min: 2, max: 30, default: 10 }, "many")).toEqual([3, 7, 10, 14, 30]);
  });

  it("tells how many rows it has only when they were counted", () => {
    expect(rowsOf({ rows: [[]], next: "n", total: 9 })).toEqual({ rows: [[]], next: "n", total: 9 });
    expect(rowsOf({ rows: [[]], next: null, total: null })).toEqual({ rows: [[]], next: null, items: [[]] });
  });

  it("is named by its code", () => {
    expect(textOfReport("library.lent")).toBe("library.report.lent");
  });
});
