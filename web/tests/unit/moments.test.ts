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

/** Moments written in the fields of a form, in the time zone of the reader. */

import { describe, expect, it } from "vitest";

import { dayEnd, dayInput, dayStart, deviceZone, fromWallClock, momentInput, momentOf, wallClock, zoneChoices } from "../../src/i18n/moments";

const MADRID = "Europe/Madrid";

describe("a field of a day and time", () => {
  it("holds the time of the reader, and gives back the same moment", () => {
    expect(momentInput("2030-01-15T09:00:00Z", MADRID)).toBe("2030-01-15T10:00");
    expect(momentOf("2030-01-15T10:00", MADRID)).toBe("2030-01-15T09:00:00.000Z");
    for (const zone of ["UTC", "Asia/Kolkata", "America/Santo_Domingo", "Pacific/Auckland"]) {
      expect(momentOf(momentInput("2030-07-01T23:45:00Z", zone), zone), zone).toBe("2030-07-01T23:45:00.000Z");
    }
  });

  it("stays the same however many times it is read and written", () => {
    let value = "2030-07-01T08:30";
    for (let i = 0; i < 5; i += 1) value = momentInput(momentOf(value, MADRID), MADRID);
    expect(value).toBe("2030-07-01T08:30");
  });

  it("takes the first of a time the clocks repeat, and an hour later than one they skip", () => {
    expect(momentOf("2030-10-27T02:30", MADRID)).toBe("2030-10-27T00:30:00.000Z");
    expect(momentOf("2030-03-31T02:30", MADRID)).toBe("2030-03-31T01:30:00.000Z");
  });

  it("holds nothing when there is no moment", () => {
    expect(momentInput(null, MADRID)).toBe("");
    expect(momentInput("soon", MADRID)).toBe("");
    expect(momentOf("", MADRID)).toBeNull();
    expect(momentOf("2030-13-01T10:00", MADRID)).toBeNull();
  });
});

describe("the time zones to choose from", () => {
  it("have the one chosen among them, once, whatever the browser knows", () => {
    for (const chosen of [undefined, "UTC", MADRID, "Etc/GMT+3"]) {
      const zones = zoneChoices(chosen).map(({ value }) => value);
      expect(new Set(zones).size).toBe(zones.length);
      for (const zone of [chosen ?? "UTC", "UTC"]) expect(zones).toContain(zone);
    }
    expect(zoneChoices().find(({ value }) => value === "America/Santo_Domingo")?.label).toBe("America/Santo Domingo");
  });
});

describe("a day chosen as such", () => {
  it("runs from its first second to its last, and comes back as the same day", () => {
    expect(dayStart("2030-01-15")).toBe("2030-01-15T00:00:00Z");
    expect(dayEnd("2030-01-15")).toBe("2030-01-15T23:59:59Z");
    expect(dayInput(dayEnd("2030-01-15"))).toBe("2030-01-15");
    expect(dayStart("")).toBeNull();
  });
});

describe("the clock of a time zone", () => {
  it("lays a moment out on the day it is there, and comes back to the moment", () => {
    const zone = deviceZone() === "Asia/Tokyo" ? MADRID : "Asia/Tokyo";
    const there = wallClock("2030-01-15T23:30:00Z", zone);
    expect([there.getDate(), there.getHours(), there.getMinutes()]).toEqual(zone === MADRID ? [16, 0, 30] : [16, 8, 30]);
    expect(fromWallClock(there, zone)).toBe("2030-01-15T23:30:00.000Z");
  });
});
