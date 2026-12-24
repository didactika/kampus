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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The tabs of a course by what the person may do in it, and the states a course may be taken to. */

import { describe, expect, it } from "vitest";

import { statesFor } from "../../src/features/admin/courses/words";
import { courseHref, coursePlaces, placeOf } from "../../src/features/course/frame/tabs";

/** The parts of the addresses of the tabs and of the menu of whoever holds some permissions. */
function places(...can: readonly string[]) {
  const { tabs, more } = coursePlaces(new Set(can));
  return { tabs: tabs.map((tab) => tab.id), more: more.map((page) => page.id) };
}

describe("the pages of a course", () => {
  it("are the course, its activities and its calendar for whoever only enters it", () => {
    expect(places("courses.course.view")).toEqual({ tabs: ["", "activities"], more: ["calendar"] });
  });

  it("add the own grades and the own progress for whoever learns in it", () => {
    expect(places("records.view_own", "progress.view_own")).toEqual({ tabs: ["", "grades", "activities", "progress"], more: ["calendar"] });
  });

  it("add what each permission of whoever teaches it opens", () => {
    expect(places("courses.course.update", "enrol.enrolment.read", "records.view_all", "progress.manage", "access.review", "events.audit.view", "activities.module.manage")).toEqual({
      tabs: ["", "settings", "participants", "grades", "activities", "progress"],
      more: ["calendar", "permissions", "log", "bin"],
    });
  });

  it("tell the one an address is of from its parts", () => {
    expect(placeOf([])).toBe("");
    expect(placeOf(["activities", "1", "settings"])).toBe("activities");
    expect(placeOf(["sections", "1", "permissions"])).toBe("permissions");
  });

  it("have the address of the course and their part", () => {
    expect([courseHref("1"), courseHref("1", "grades")]).toEqual(["/courses/1", "/courses/1/grades"]);
  });
});

describe("the states a course may be taken to", () => {
  it("are those the person has the permission of", () => {
    expect(statesFor("published", new Set(["courses.course.update"]), false)).toEqual(["draft"]);
    expect(statesFor("published", new Set(["courses.course.update", "courses.course.archive"]), false)).toEqual(["archived", "draft"]);
    expect(statesFor("archived", new Set(["courses.course.archive"]), false)).toEqual(["published"]);
  });

  it("include its deletion, and keeping it, for its owners", () => {
    expect(statesFor("draft", new Set(["courses.course.update"]), true)).toEqual(["published", "deletion_scheduled"]);
    expect(statesFor("deletion_scheduled", new Set(), true)).toEqual(["draft"]);
    expect(statesFor("deletion_scheduled", new Set(["courses.course.update"]), false)).toEqual([]);
  });
});
