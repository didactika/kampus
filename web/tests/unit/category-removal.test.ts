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

/** What deleting a category of grades asks for before the API lets it go. */

import { describe, expect, it } from "vitest";

import { removalOf } from "../../src/features/course/grades/category-removal";
import type { CategoryView, RecordView } from "../../src/features/course/grades/types";

const category = (id: string, parent: string | null) => ({ id, parent, name: `Category ${id}` }) as CategoryView;
const record = (id: string, within: string, more: Partial<RecordView> = {}) => ({ id, category: within, kind: "manual", title: `Record ${id}`, locked_at: null, ...more }) as RecordView;

describe("deleting a category", () => {
  const root = category("root", null);
  const labs = category("labs", "root");

  it("moves its records in their order, and neither its total nor the records of others", () => {
    const records = [record("2", "labs"), record("1", "labs", { kind: "activity" }), record("3", "root"), record("t", "root", { kind: "category_total" })];
    expect(removalOf(labs, records, [root, labs])).toEqual({ moving: [records[0], records[1]], categories: [], locked: [] });
  });

  it("names the categories and the locked records it holds, which cannot move", () => {
    const inner = category("inner", "labs");
    const records = [record("1", "labs", { locked_at: "2026-01-01T00:00:00Z" }), record("t", "labs", { kind: "category_total" })];
    expect(removalOf(labs, records, [root, labs, inner])).toEqual({ moving: [records[0]], categories: ["Category inner"], locked: ["Record 1"] });
  });
});
