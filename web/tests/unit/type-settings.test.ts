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

/** The settings of a type in the editor of a course: their groups, the rules that go with what it supports, and rows. */

import { describe, expect, it } from "vitest";

import { problemOf } from "../../src/features/admin/settings/format";
import { newRow, rowsOf, type RowsKind } from "../../src/features/admin/settings/rows";
import { groupsOf, othersOf, rulesOf } from "../../src/features/course/builder/type-settings";

const text = { type: "text", max: 5 } as const;
const OPTIONS: RowsKind = { type: "rows", max: 2, fields: [{ key: "text", kind: text }, { key: "limit", kind: { type: "integer", min: 0, max: 10 } }] };

describe("the settings of a type", () => {
  it("are in groups, without the empty ones", () => {
    const settings = ["max_grade", "question", "due_at", "attempts"].map((key) => ({ key, kind: text }));
    expect(groupsOf(settings).map((group) => [group.code, group.settings.map((s) => s.key)])).toEqual([
      ["about", ["question"]],
      ["dates", ["due_at", "attempts"]],
      ["grade", ["max_grade"]],
    ]);
    expect(groupsOf([{ key: "content", kind: text }]).map((group) => group.code)).toEqual(["about"]);
  });

  it("leave those few people change out of the groups", () => {
    const settings = [
      { key: "question", kind: text },
      { key: "words", kind: text, more: true },
    ];
    expect(groupsOf(settings).flatMap((group) => group.settings.map((s) => s.key))).toEqual(["question"]);
    expect(othersOf(settings).map((s) => s.key)).toEqual(["words"]);
  });

  it("offer only the rules that go with what it supports", () => {
    expect(rulesOf({ features: ["copy"] })).toEqual(["manual", "view"]);
    expect(rulesOf({ features: ["submissions"] })).toEqual(["manual", "view", "submit"]);
    expect(rulesOf({ features: ["grading", "submissions"] })).toEqual(["manual", "view", "submit", "grade", "pass"]);
    expect(rulesOf({ features: ["inline"] })).toEqual(["manual"]);
    expect(rulesOf(undefined)).toHaveLength(5);
  });
});

describe("a list of rows", () => {
  it("starts each row with an identifier of its own and a value for each field", () => {
    const [one, two] = [newRow(OPTIONS), newRow(OPTIONS)];
    expect(one).toEqual({ id: one.id, text: "", limit: 0 });
    expect(one.id).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    expect(one.id).not.toBe(two.id);
    expect(rowsOf("")).toEqual([]);
  });

  it("says when there are too many or one of them is wrong", () => {
    const row = { ...newRow(OPTIONS), text: "Yes" };
    expect(problemOf({ kind: OPTIONS }, [row])).toBeNull();
    expect(problemOf({ kind: OPTIONS }, [row, row, row])).toBe("length");
    expect(problemOf({ kind: OPTIONS }, [{ ...row, text: "Too long" }])).toBe("length");
    expect(problemOf({ kind: OPTIONS }, [{ ...row, limit: 11 }])).toBe("range");
  });
});

describe("a number with decimals", () => {
  it("has two at most and is within its range", () => {
    const setting = { kind: { type: "decimal", min: 0, max: 10 } } as const;
    expect(problemOf(setting, 7.25)).toBeNull();
    expect(problemOf(setting, 7.255)).toBe("range");
    expect(problemOf(setting, 11)).toBe("range");
  });
});
