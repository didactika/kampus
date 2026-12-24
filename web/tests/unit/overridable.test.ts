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

/** Which permissions are offered to be changed in a place. */

import { describe, expect, it } from "vitest";

import type { PermissionInfo } from "../../src/api/types";
import { overridable, type PlaceKind } from "../../src/features/admin/roles/overridable";

/** A permission that means something down to a kind of place. */
const down = (lowest_kind: PlaceKind): PermissionInfo => ({ code: `test.${lowest_kind}.view`, module: "test", kind: "read", risks: [], lowest_kind });

describe("the permissions a place may change", () => {
  const all = (["campus", "category", "course", "section", "activity"] as const).map(down);
  const offered = (kind: PlaceKind) => overridable(all, kind).map((permission) => permission.lowest_kind);

  it("are those that mean something there or below", () => {
    expect(offered("category")).toEqual(["category", "course", "section", "activity"]);
    expect(offered("section")).toEqual(["section", "activity"]);
    expect(offered("activity")).toEqual(["activity"]);
  });
});
