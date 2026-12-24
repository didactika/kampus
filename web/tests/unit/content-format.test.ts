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

/** The files inside a text: found by their identifiers, and given the links that were made for the reader. */

import { describe, expect, it } from "vitest";

import { asKept, fileOf, filesIn, withLinks } from "../../src/features/editor/content-format";

const PICTURE = "0193a000-0000-7000-8000-000000000001";
const SYLLABUS = "0193a000-0000-7000-8000-000000000002";
const TEXT = `<p>See <a href="kampus-file:${SYLLABUS}">the syllabus</a></p><img src="kampus-file:${PICTURE}" alt="A cell"><img src="kampus-file:${PICTURE}" alt="Again">`;

describe("the files inside a text", () => {
  it("are found once each", () => {
    expect(filesIn(TEXT)).toEqual([SYLLABUS, PICTURE]);
    expect(filesIn("<p>kampus-file:nothing</p>")).toEqual([]);
    expect(fileOf(`kampus-file:${PICTURE}`)).toBe(PICTURE);
    expect(fileOf("https://example.org")).toBeNull();
  });

  it("load nothing until their links come, and a link to one stays a link", () => {
    const shown = withLinks(TEXT, new Map());
    expect(shown).toContain(`<img data-file="${PICTURE}" alt="A cell">`);
    expect(shown).toContain(`<a data-file="${SYLLABUS}" href="#">the syllabus</a>`);
  });

  it("are written by the editor where the browser does not look for them, and kept in their place", () => {
    expect(asKept(`<p>data-src</p><img data-src="kampus-file:${PICTURE}" alt="A cell">`)).toBe(`<p>data-src</p><img src="kampus-file:${PICTURE}" alt="A cell">`);
  });

  it("have the address of their link, which cannot end the attribute it is in", () => {
    const shown = withLinks(TEXT, new Map([[PICTURE, 'http://files.example.org/a?expires=1&signature="x']]));
    expect(shown).toContain(`src="http://files.example.org/a?expires=1&amp;signature=&quot;x"`);
    expect(shown).not.toContain("kampus-file:");
  });
});
