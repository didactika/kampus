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

/** What a person may do in a scope: only what the API says, and nothing where it says nothing. */

import { describe, expect, it, vi } from "vitest";

import { optional } from "../../src/api/server";
import { abilitiesIn } from "../../src/features/session/abilities";

vi.mock("../../src/api/server", () => ({ optional: vi.fn() }));

describe("what a person may do in a scope", () => {
  it("is any of what is asked that the API lists there", async () => {
    vi.mocked(optional).mockResolvedValue([{ code: "records.view_all" }, { code: "progress.manage" }]);
    const may = await abilitiesIn("s1");
    expect(optional).toHaveBeenCalledWith("/access/scopes/s1/abilities", []);
    expect(may("records.view_all")).toBe(true);
    expect(may("progress.view_all", "progress.manage")).toBe(true);
    expect(may("activities.module.manage")).toBe(false);
  });

  it("is nothing when the scope is not for the person", async () => {
    vi.mocked(optional).mockImplementation(async (_, fallback) => fallback);
    expect((await abilitiesIn("s2"))("records.view_all")).toBe(false);
  });
});
