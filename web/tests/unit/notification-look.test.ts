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

/** What a notification says it is about, and where it leads. */

import { describe, expect, it } from "vitest";

import { aboutOf, placeOf } from "../../src/features/notifications/look";

describe("a notification", () => {
  it("names the item and its course, leaving out what it does not know", () => {
    expect(aboutOf({ about: "Final essay", course_name: "Biology" })).toBe("Final essay · Biology");
    expect(aboutOf({ course_name: "Biology" })).toBe("Biology");
    expect(aboutOf({ about: "", course: 3 })).toBe("");
  });

  it("leads to its activity, at what it tells of, or else to the grades of its course or to the course, or nowhere", () => {
    expect(placeOf({ course: "c1", module: "m1" })).toBe("/courses/c1/activities/m1");
    expect(placeOf({ course: "c1", module: "m1", asked: { discussion: "d1", message: "e1", count: 2 } })).toBe("/courses/c1/activities/m1?discussion=d1&message=e1");
    expect(placeOf({ course: "c1", record: "r1" })).toBe("/courses/c1/grades");
    expect(placeOf({ course: "c1" })).toBe("/courses/c1");
    expect(placeOf({ report: "progress.completion", course: "c1" })).toBe("/courses/c1/reports/progress.completion");
    expect(placeOf({ report: "users.absent", course: null })).toBe("/admin/reports/users.absent");
    expect(placeOf({ report: null, course: "c1" })).toBe("/courses/c1");
    expect(placeOf({ module: "m1" })).toBeNull();
  });
});
