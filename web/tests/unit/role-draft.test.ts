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

/** What is sent of a role someone changed: only what differs, and all of it together. */

import { describe, expect, it } from "vitest";

import type { RoleView } from "../../src/api/types";
import { changeOf, rolesIn, UNTOUCHED, valueIn } from "../../src/features/admin/roles/role-draft";

/** A role as the API answers it. */
const ROLE: RoleView = {
  id: "tutor",
  short_name: "tutor",
  template: "teacher",
  kinds: ["course"],
  second_factor_required: false,
  version: 3,
  values: { "access.review": "allow" },
  protected: [],
  allowances: { grant: ["learner"], override: [], view_as: [] },
  standard: false,
};

describe("what changes of a role", () => {
  it("is nothing while it reads as it was", () => {
    expect(changeOf(ROLE, "Tutor", UNTOUCHED)).toEqual({ change: {}, count: 0 });
    const back = { name: " Tutor ", kinds: ["course"], allowances: { grant: ["learner"] }, values: new Map([["access.review", "allow" as const]]) };
    expect(changeOf(ROLE, "Tutor", back)).toEqual({ change: {}, count: 0 });
  });

  it("is only what differs, a value taken away as null", () => {
    const draft = {
      name: "Practice tutor",
      kinds: ["course", "section"],
      values: new Map([
        ["access.review", "none" as const],
        ["access.view_as", "deny" as const],
      ]),
    };
    expect(changeOf(ROLE, "Tutor", draft)).toEqual({
      change: { short_name: "Practice tutor", kinds: ["course", "section"], values: { "access.review": null, "access.view_as": "deny" } },
      count: 4,
    });
    expect(valueIn(ROLE, draft, "access.review")).toBe("none");
    expect(valueIn(ROLE, UNTOUCHED, "access.view_as")).toBe("none");
  });

  it("carries every role it may act on when one of the lists changes", () => {
    const draft = { allowances: { view_as: ["guest"] }, values: new Map() };
    expect(changeOf(ROLE, "Tutor", draft)).toEqual({ change: { allowances: { grant: ["learner"], override: [], view_as: ["guest"] } }, count: 1 });
    expect(rolesIn(ROLE, draft, "grant")).toEqual(["learner"]);
  });
});
