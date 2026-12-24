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

/** The map of the administration, by what whoever reads it may open. */

import { describe, expect, it } from "vitest";

import { adminMap, pageOf } from "../../src/features/admin/sections";

/** The addresses of the pages of a map. */
const pages = (can: readonly string[], modules: readonly string[] = []) => adminMap(modules, can).flatMap((category) => category.pages.map((page) => page.href));

describe("the map of the administration", () => {
  it("shows only the pages the person may open, and no category without any", () => {
    expect(pages(["customise.rule.manage", "courses.course.view"])).toEqual(["/admin/automation/rules"]);
    expect(adminMap([], ["customise.rule.manage"]).map((category) => category.id)).toEqual(["automation"]);
    expect(pages([])).toEqual([]);
  });

  it("opens a page with any of its permissions", () => {
    expect(pages(["privacy.request.approve"])).toEqual(["/admin/privacy/requests"]);
  });

  it("has a page for the settings of each module given, which are those the person may change", () => {
    expect(pages([], ["courses", "plugin_x"])).toEqual(["/admin/settings/courses", "/admin/settings/plugin_x"]);
  });

  it("knows the page an address belongs to", () => {
    expect(pageOf(adminMap([], ["access.review"]), "/admin/roles/check")?.page.label).toBe("admin.page.check");
  });
});
