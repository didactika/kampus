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

/** An activity that asks for nothing never holds back the progress of a person. */

import { describe, expect, it } from "vitest";

import type { ActivityState, CourseModule } from "../../src/api/types";
import { advanceOf } from "../../src/features/course/advance";

const modules = ["read", "practise", "browse"].map((id) => ({ id }) as CourseModule);
const state = (course_module: string, now: string) => ({ course_module, state: now }) as ActivityState;

describe("how far a person has gone", () => {
  it("counts only the activities that ask for something", () => {
    expect(advanceOf(modules, [state("read", "done"), state("browse", "in_progress")], ["read", "practise"])).toEqual({ done: 1, total: 2 });
  });

  it("is whole when everything asked for is done, passed or not needing a grade", () => {
    expect(advanceOf(modules, [state("read", "done"), state("practise", "done_passed")], ["read", "practise"])).toEqual({ done: 2, total: 2 });
  });

  it("is nothing where nothing is asked for", () => {
    expect(advanceOf(modules, [], [])).toEqual({ done: 0, total: 0 });
  });
});
