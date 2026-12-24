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

/** The days a calendar shows and the rules of entries that repeat. */

import { describe, expect, it } from "vitest";

import { addDays, dayKey, dayOf, daysOf, daysWith, readRule, ruleOf, startOfWeek, step } from "../../src/features/calendar/dates";
import { draftOfNew, withAllDay } from "../../src/features/calendar/draft";

describe("the days of a calendar", () => {
  const anchor = new Date(2030, 0, 15);

  it("shows whole weeks of a month, from the day weeks start on", () => {
    const monday = daysOf("month", anchor, 1);
    expect(monday.length % 7).toBe(0);
    expect(dayKey(monday[0]!)).toBe("2029-12-31");
    expect(dayKey(monday.at(-1)!)).toBe("2030-02-03");
    expect(dayKey(daysOf("month", anchor, 0)[0]!)).toBe("2029-12-30");
  });

  it("shows the week of a day and the days ahead of an agenda", () => {
    expect(daysOf("week", anchor, 1).map(dayKey)).toEqual(["2030-01-14", "2030-01-15", "2030-01-16", "2030-01-17", "2030-01-18", "2030-01-19", "2030-01-20"]);
    expect(dayKey(startOfWeek(anchor, 0))).toBe("2030-01-13");
    expect(daysOf("agenda", anchor, 1)).toHaveLength(30);
  });

  it("moves a month, a week or an agenda at a time", () => {
    expect(dayKey(step("month", new Date(2030, 0, 31), 1))).toBe("2030-02-01");
    expect(dayKey(step("week", anchor, -1))).toBe("2030-01-08");
    expect(dayKey(step("agenda", anchor, 1))).toBe("2030-02-14");
  });

  it("reads a day from its key, and today from anything else", () => {
    expect(dayKey(dayOf("2030-02-28"))).toBe("2030-02-28");
    expect(dayKey(dayOf("nope", new Date(2030, 4, 5, 13)))).toBe("2030-05-05");
  });

  it("places an item on every day it lasts, an end at midnight left out", () => {
    const days = daysOf("week", anchor, 1);
    expect(daysWith(new Date(2030, 0, 15, 9), new Date(2030, 0, 15, 10), days)).toEqual(["2030-01-15"]);
    expect(daysWith(new Date(2030, 0, 15), addDays(new Date(2030, 0, 15), 2), days)).toEqual(["2030-01-15", "2030-01-16"]);
    expect(daysWith(new Date(2030, 0, 16, 9), null, days)).toEqual(["2030-01-16"]);
  });
});

describe("the rule of an entry that repeats", () => {
  it("is written and read as the server keeps it", () => {
    expect(ruleOf("", "")).toBeNull();
    expect(ruleOf("weekly", "")).toBe("FREQ=WEEKLY");
    expect(ruleOf("daily", "2030-03-01")).toBe("FREQ=DAILY;UNTIL=20300301");
    expect(readRule("FREQ=DAILY;UNTIL=20300301")).toEqual({ repeat: "daily", until: "2030-03-01", simple: true });
    expect(readRule(null)).toEqual({ repeat: "", until: "", simple: true });
  });

  it("says when a rule holds more than the form writes", () => {
    expect(readRule("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE").simple).toBe(false);
  });
});

describe("an entry that starts lasting whole days", () => {
  const late = draftOfNew(new Date(2030, 0, 15), "me", new Date(2030, 0, 15, 23, 35));

  it("does not take the day that begins when it ends", () => {
    expect([late.starts, late.ends]).toEqual(["2030-01-15T23:00", "2030-01-16T00:00"]);
    expect(withAllDay(late, true)).toMatchObject({ starts: "2030-01-15", ends: "2030-01-15" });
  });

  it("keeps every day it goes into", () => {
    expect(withAllDay({ ...late, ends: "2030-01-16T00:30" }, true)).toMatchObject({ starts: "2030-01-15", ends: "2030-01-16" });
  });
});
