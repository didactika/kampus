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


/** The access conditions of a course module as a list, read from and written to the tree of the API. */

import { describe, expect, it } from "vitest";

import { accessOf, blank, conditionsOf, listOf, treeOf } from "../../src/features/course/builder/conditions";

describe("the conditions of a course module", () => {
  it("read a level of leaves, turned around or not, and write the same tree back", () => {
    const tree = {
      operator: "any" as const,
      children: [
        { operator: "leaf" as const, kind: "activities.date", params: { opens_at: "2026-01-01T00:00:00Z" } },
        { operator: "not" as const, children: [{ operator: "leaf" as const, kind: "activities.group", params: { group: "g" } }] },
      ],
    };
    const listed = listOf(tree)!;
    expect(listed.combine).toBe("any");
    expect(listed.conditions.map((c) => [c.kind, c.negated])).toEqual([
      ["activities.date", false],
      ["activities.group", true],
    ]);
    expect(treeOf(listed)).toEqual(tree);
  });

  it("are none for an empty tree, and refuse a tree nested deeper than a list", () => {
    expect(listOf({ operator: "all", children: [] })).toEqual({ combine: "all", conditions: [] });
    expect(listOf({ operator: "all", children: [{ operator: "any", children: [] }] })).toBeNull();
    expect(blank("records.grade").params).toEqual({});
  });

  it("are none, and the activity open, where the API has none", () => {
    expect(accessOf(null)).toEqual({ listed: { combine: "all", conditions: [] }, shown: true });
    expect(accessOf({ show_when_unmet: false, tree: { operator: "any", children: [] } })).toEqual({ listed: { combine: "any", conditions: [] }, shown: false });
  });

  it("are taken away when the last one goes, and left alone when nobody changed them or they cannot be shown", () => {
    expect(conditionsOf({ listed: { combine: "all", conditions: [] }, shown: true })).toBeNull();
    expect(conditionsOf(null)).toBeUndefined();
    expect(conditionsOf({ listed: null, shown: true })).toBeUndefined();
    expect(conditionsOf({ listed: { combine: "all", conditions: [blank("activities.date")] }, shown: false })).toMatchObject({ show_when_unmet: false, tree: { operator: "all" } });
  });
});
