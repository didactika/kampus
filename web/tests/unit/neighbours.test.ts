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

/** The way from one activity to the next passes over those not listed and those the person may not open. */

import { describe, expect, it } from "vitest";

import type { CourseModule } from "../../src/api/types";
import { neighbours } from "../../src/features/course/activity/neighbours";

const activity = (id: string, given: Partial<CourseModule> = {}) => ({ id, title: id.toUpperCase(), on_course_page: true, available: true, ...given }) as CourseModule;

describe("the activities beside one", () => {
  const course = [activity("a"), activity("b", { available: false }), activity("c"), activity("d", { on_course_page: false }), activity("e")];

  it("are the closest listed ones the person may open", () => {
    expect(neighbours(course, "c")).toEqual({ previous: { id: "a", title: "A" }, next: { id: "e", title: "E" } });
  });

  it("are none at the ends of the course", () => {
    expect(neighbours(course, "a").previous).toBeNull();
    expect(neighbours(course, "e").next).toBeNull();
  });

  it("are none for an activity the course does not show", () => {
    expect(neighbours(course, "z")).toEqual({ previous: null, next: null });
  });
});
