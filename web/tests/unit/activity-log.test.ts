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

/** What the audit log is asked, and the names its entries are told with. */

import { describe, expect, it } from "vitest";

import type { AuditEntry } from "../../src/api/types";
import { type Ask, EVERYTHING, logAddress, withNames } from "../../src/features/admin/system/log";

/** The parameters of an address. */
const asked = (address: string) => Object.fromEntries(new URL(address, "http://example.org").searchParams);

describe("the audit log", () => {
  it("is asked for whole days, as the clock of the reader tells them", () => {
    expect(asked(logAddress("s", EVERYTHING, "UTC")(50))).toEqual({ limit: "50" });
    const day = { ...EVERYTHING, from: "2030-03-31", until: "2030-03-31" };
    expect(asked(logAddress("s", day, "UTC")(50))).toMatchObject({ from: "2030-03-31T00:00:00.000Z", until: "2030-04-01T00:00:00.000Z" });
    // The clocks of Madrid go forward that day, which is an hour shorter.
    expect(asked(logAddress("s", day, "Europe/Madrid")(50))).toMatchObject({ from: "2030-03-30T23:00:00.000Z", until: "2030-03-31T22:00:00.000Z" });
  });

  it("is asked for a person who did it or whom it is about", () => {
    expect(asked(logAddress("s", { ...EVERYTHING, person: "ada" }, "UTC")(50))).toEqual({ person: "ada", limit: "50" });
  });

  it("leaves out a date that is not one", () => {
    expect(asked(logAddress("s", { ...EVERYTHING, type: "courses.course_created", until: "yesterday" }, "UTC")(50))).toEqual({ code: "courses.course_created", limit: "50" });
  });

  it("names who and where at once, and tells nothing of whom the reader may not see", async () => {
    const entry = (change: Partial<AuditEntry>): AuditEntry => ({ id: "1", event: "e", code: "access.grant_created", scope: "physics", actor: "ada", object: "grant", subject: "leo", involved: { role: "r1", principal: "leo" }, summary: "", at: "2030-01-01T00:00:00Z", ...change });
    const calls: string[] = [];
    const ask = (async (path: string, fallback: unknown) => {
      calls.push(path);
      if (path.startsWith("/courses/whereabouts")) return [{ scope: "physics", course: "c1", category: null, name: "Physics" }];
      if (path === "/access/scopes/physics/roles") return [{ id: "r1", short_name: "teacher" }];
      return path.includes("ada") ? { items: [{ id: "ada", username: "ada" }] } : fallback;
    }) as Ask;
    const page = await withNames("campus", "physics", { items: [entry({}), entry({ id: "2", actor: null })], next: null }, ask);
    expect(calls).toHaveLength(3);
    expect(Object.keys(page.people)).toEqual(["ada"]);
    expect(page.places["physics"]?.name).toBe("Physics");
    expect(page.roles["r1"]?.short_name).toBe("teacher");
  });
});
