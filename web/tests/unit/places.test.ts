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

/** The places of the main navigation: which one holds a page, and the menu a campus starts from. */

import { describe, expect, it } from "vitest";

import { iconOf, placeOf, USUAL_PLACES, usualMenu } from "../../src/features/navigation/places";

const usual = [...USUAL_PLACES.map(({ href }) => href), "/admin"];

describe("the places of the main navigation", () => {
  it("hold their page and those under it", () => {
    expect(["/", "/my-courses", "/courses", "/admin", "/admin/people"].map((path) => placeOf(path, usual))).toEqual(["/", "/my-courses", "/courses", "/admin", "/admin"]);
    expect(placeOf("/messages", usual), "what waits for the person has a place of its own").toBeNull();
  });

  it("have a course among those of the person, or in the catalogue for a campus without that place", () => {
    expect(placeOf("/courses/c1/grades", usual)).toBe("/my-courses");
    expect(placeOf("/courses/c1/grades", ["/", "/courses"])).toBe("/courses");
  });

  it("choose the nearest one when several hold a page", () => {
    expect(placeOf("/admin/people/groups", ["/admin", "/admin/people"])).toBe("/admin/people");
  });

  it("have the icon of where they lead", () => {
    expect(["/", "/my-courses", "/courses", "https://example.org", "/other"].map(iconOf)).toEqual(["home", "school", "menu_book", "open_in_new", "arrow_forward"]);
  });

  it("are the items a campus starts its own menu from, named in each language", () => {
    const [home, own, catalogue] = usualMenu(["en", "es"], (language, name) => `${language}:${name}`);
    expect(home).toEqual({ label: "en:nav.home", labels: { en: "en:nav.home", es: "es:nav.home" }, target: "/", permission: null, children: [] });
    expect([own?.target, catalogue?.target]).toEqual(["/my-courses", "/courses"]);
  });
});
