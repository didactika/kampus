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

import { describe, expect, it } from "vitest";

import type { CourseModule } from "../../src/api/types";
import { countOf, inlineTexts, isInline, withPage } from "../../src/features/course/inline";

const module = (id: string, type: string, settings: Readonly<Record<string, unknown>> = {}) => ({ id, type, settings }) as unknown as CourseModule;
const types = [
  { code: "text", features: ["copy", "inline"], settings: [{ key: "tone", kind: { type: "boolean" } }, { key: "words", kind: { type: "content", max: 10 } }] },
  { code: "page", features: ["copy"], settings: [{ key: "words", kind: { type: "content", max: 10 } }] },
] as unknown as Parameters<typeof inlineTexts>[0];

describe("the activities shown in the content of a course", () => {
  const modules = [[module("a", "text", { tone: true, words: "<p>Hello</p>" }), module("b", "page", { words: "<p>Apart</p>" })], [module("c", "text"), module("d", "gone")]];

  it("tell their text by the activity, and the others tell none", () => {
    expect(inlineTexts(types, modules)).toEqual({ a: "<p>Hello</p>", c: "" });
  });

  it("are not counted among the activities, nor are those kept out of the page of the course", () => {
    const listed = modules.flat().map((one) => ({ ...one, on_course_page: one.id !== "d" }));
    const more = [...listed, { ...module("e", "page"), on_course_page: true }];
    expect(countOf(more, (one) => isInline(types.find((type) => type.code === one.type)))).toBe(2);
  });

  it("are left out of what has a page", () => {
    expect(withPage(types, modules).map((list) => list.map((one) => one.id))).toEqual([["b"], ["d"]]);
  });
});
