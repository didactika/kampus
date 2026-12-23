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

/** Where the people who hold a role are read, and how each is named. */

import { describe, expect, it } from "vitest";

import { memberName, membersAddress } from "../../src/features/admin/roles/members";

describe("the people who hold a role", () => {
  it("are read from the start and then after the last one", () => {
    expect(membersAddress("campus", "role")).toBe("/users/scopes/campus/roles/role/members");
    expect(membersAddress("campus", "role", "a+b=")).toBe("/users/scopes/campus/roles/role/members?after=a%2Bb%3D");
  });

  it("go by the name they show, then by the one they sign in with", () => {
    expect(memberName({ name: "Ada Park", username: "ada", account: "1" })).toBe("Ada Park");
    expect(memberName({ name: "", username: "ada", account: "1" })).toBe("ada");
    expect(memberName({ name: "", username: null, account: "1" })).toBe("1");
  });
});
