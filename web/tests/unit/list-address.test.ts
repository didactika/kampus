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

/** What is asked of a list, kept in the address, and what the API is asked for it. */

import { describe, expect, it } from "vitest";

import { codeOf } from "../../src/features/admin/code";
import { accountsById, NOBODY } from "../../src/features/admin/people/by-id";
import { accountsAddress, EVERYONE } from "../../src/features/admin/people/query";
import { readFrom, written } from "../../src/features/lists/useAddress";

const USUAL = { q: "", status: "all" };

describe("the address of a list", () => {
  it("says only what is not usual, and keeps what is not of the list", () => {
    expect(written("tab=people&status=active", USUAL, { q: "ada", status: "all" })).toBe("tab=people&q=ada");
    expect(written("?q=ada", USUAL, USUAL)).toBe("");
  });

  it("gives back what was asked", () => {
    expect(readFrom("tab=people&q=ada", USUAL)).toEqual({ q: "ada", status: "all" });
  });

  it("asks the API for the accounts, page by page", () => {
    expect(accountsAddress("c1", EVERYONE)).toBe("/identity/campuses/c1/accounts?limit=25");
    expect(accountsAddress("c1", { q: " ada ", status: "active", kind: "service" }, "next")).toBe("/identity/campuses/c1/accounts?limit=25&q=ada&status=active&kind=service&after=next");
  });
});

describe("the accounts behind some ids", () => {
  it("are asked for together, once each, leaving out those not found", async () => {
    const asked: string[] = [];
    const found = await accountsById("c1", ["a", "b", "a"], async (address) => {
      asked.push(address);
      return { items: [{ id: "a", username: "ada" }] } as never;
    });
    expect(asked).toEqual(["/identity/campuses/c1/accounts?limit=200&ids=a,b"]);
    expect([...found.keys()]).toEqual(["a"]);
  });

  it("are not asked for when there are none, and go in batches when there are many", async () => {
    const asked: string[] = [];
    const read = async (address: string) => (asked.push(address), NOBODY);
    await accountsById("c1", [], read);
    expect(asked).toEqual([]);
    await accountsById("c1", Array.from({ length: 401 }, (_, i) => `p${i}`), read);
    expect(asked).toHaveLength(3);
  });
});

describe("the code of a name", () => {
  it("keeps letters, digits and underscores, without marks", () => {
    expect(codeOf("Año nuevo: 2030")).toBe("ano_nuevo_2030");
    expect(codeOf("  ***  ", "field")).toBe("field");
    expect(codeOf(`${"a".repeat(59)} b`)).toBe("a".repeat(59));
  });
});
