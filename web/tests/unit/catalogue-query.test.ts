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


/** What the person asks of the catalogue: read from and written to the address, and sent to the server. */

import { describe, expect, it } from "vitest";

import { FRESH, narrowing, readQuery, searchParams, writeQuery } from "../../src/features/courses/query";
import { subjectIcon } from "../../src/features/courses/subject";

describe("the query of the catalogue", () => {
  it("survives the address and leaves out what the catalogue decides", () => {
    const query = { ...FRESH, q: "phys", categories: ["science"], states: ["draft"], languages: ["es"], fields: { level: ["basic", "expert"] }, sort: "starts", view: "list" as const, page: 2, size: 24, search: "new" };
    expect(readQuery(writeQuery(query))).toEqual(query);
    expect(writeQuery(FRESH).toString()).toBe("");
    expect(readQuery(new URLSearchParams("")), "an address without parameters is a fresh catalogue").toEqual(FRESH);
    expect(readQuery(new URLSearchParams("view=nope&page=-3&size=x"))).toEqual(FRESH);
  });

  it("counts pages from 1 in the address and from 0 in the page", () => {
    expect(writeQuery({ ...FRESH, page: 1 }).get("page")).toBe("2");
    expect(readQuery(new URLSearchParams("page=1")).page).toBe(0);
    expect(readQuery(new URLSearchParams("size=0")).size, "every course is a size asked for on purpose").toBe(0);
  });

  it("asks the server without the layout and in the language of the reader", () => {
    const params = searchParams({ ...FRESH, q: "art", view: "list", fields: { level: ["basic"] } }, "es");
    expect(params.get("view")).toBeNull();
    expect(params.get("locale")).toBe("es");
    expect(params.getAll("field.level")).toEqual(["basic"]);
  });

  it("counts the filters it narrows by", () => {
    expect(narrowing(FRESH)).toBe(0);
    expect(narrowing({ ...FRESH, q: "x", categories: ["a"], states: ["draft"], fields: { level: ["basic", "expert"] } })).toBe(4);
  });
});

describe("the subject of a course", () => {
  it("is told from its names and category", () => {
    expect(subjectIcon("Física cuántica")).toBe("science");
    expect(subjectIcon("Intro", "MAT101")).toBe("calculate");
    expect(subjectIcon("Something")).toBe("auto_stories");
  });
});
