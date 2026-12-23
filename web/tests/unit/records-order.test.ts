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

/** The order of the records of a course: the one the teacher gave them, category by category, with the totals after. */

import { describe, expect, it } from "vitest";

import { ordered, type CategoryView, type RecordView } from "../../src/features/course/grades/types";

const category = (id: string, parent: string | null, sort_key: string) => ({ id, parent, sort_key }) as CategoryView;
const record = (id: string, within: string | null, sort_key: string, kind = "manual", total_of: string | null = null) => ({ id, category: within, sort_key, kind, total_of }) as RecordView;

describe("the records of a course", () => {
  it("follow their keys as the API sorts them, capitals before small letters", () => {
    const records = [record("second", null, "k"), record("third", null, "kV"), record("first", null, "V")];
    expect(ordered(records, []).map((r) => r.id)).toEqual(["first", "second", "third"]);
  });

  it("go by category, each followed by its total, and the total of the course is last", () => {
    const categories = [category("root", null, "V"), category("labs", "root", "k"), category("tests", "root", "V")];
    const records = [record("course", null, "V", "course_total", "root"), record("lab", "labs", "V"), record("labs-total", "root", "k", "category_total", "labs"), record("test", "tests", "V"), record("tests-total", "root", "V", "category_total", "tests"), record("loose", "root", "a")];
    expect(ordered(records, categories).map((r) => r.id)).toEqual(["loose", "test", "tests-total", "lab", "labs-total", "course"]);
  });
});
