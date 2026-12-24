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

/** The index of a course: what it tells of each section and activity. */

import { describe, expect, it } from "vitest";

import type { ActivityState, CourseModule, Section } from "../../src/api/types";
import { indexOf } from "../../src/features/course/frame/index-data";

const section = (id: string, parent: string | null = null) => ({ id, title: id, parent }) as unknown as Section;
const module = (id: string, extra: object = {}) => ({ id, title: id, type: "activities.page", available: true, on_course_page: true, visibility: { mode: "shown" }, ...extra }) as unknown as CourseModule;

describe("the index of a course", () => {
  it("has each section as deep as it is, with its own activities", () => {
    const index = indexOf([section("one"), section("inner", "one"), section("two")], [[module("a")], [module("b")], []], [], [], []);
    expect(index.map(({ id, depth, activities }) => [id, depth, activities.map((one) => one.id)])).toEqual([["one", 0, ["a"]], ["inner", 1, ["b"]], ["two", 0, []]]);
  });

  it("leaves out the activities that are not on the page of the course", () => {
    expect(indexOf([section("one")], [[module("a", { on_course_page: false }), module("b")]], [], [], [])[0]!.activities.map((one) => one.id)).toEqual(["b"]);
  });

  it("tells the state of what the person has to complete, and nothing of the rest", () => {
    const progress = [{ course_module: "a", state: "completed" }] as unknown as ActivityState[];
    const activities = indexOf([section("one")], [[module("a"), module("b"), module("c")]], progress, ["a", "b"], [])[0]!.activities;
    expect(activities.map((one) => one.state)).toEqual(["completed", "not_started", null]);
  });

  it("marks what is hidden and what cannot be opened yet", () => {
    const activities = indexOf([section("one")], [[module("a", { visibility: { mode: "hidden" } }), module("b", { available: false })]], [], [], [])[0]!.activities;
    expect(activities.map(({ hidden, available }) => [hidden, available])).toEqual([[true, true], [false, false]]);
  });
});
