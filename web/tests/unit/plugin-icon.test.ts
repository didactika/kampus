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

import { drawingOf } from "../../scripts/plugin-icon";

/** A drawing with something in it. */
const svg = (shapes: string) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">${shapes}</svg>`;

describe("the icon a plugin brings", () => {
  it("is its shapes alone, named as its file", () => {
    const file = `<?xml version="1.0"?>\n<!-- A compass. -->\n${svg('\n  <path d="M0 0h24v24" />\n  <circle cx="12" cy="12" r="3"/>\n')}\n`;
    expect(drawingOf("crates/widget/plugins/walk/web/icons/compass.svg", file)).toEqual({ name: "compass", svg: svg('<path d="M0 0h24v24"/><circle cx="12" cy="12" r="3"/>') });
  });

  it("is refused with anything that runs, loads or paints, or with another name", () => {
    for (const shapes of ["", "<script>alert(1)</script>", '<path onload="x" d="M0 0"/>', '<path fill="#f00" d="M0 0"/>', '<image href="https://example.org/a.png"/>', "<style>path{}</style>", "text"]) {
      expect(() => drawingOf("icons/compass.svg", svg(shapes)), shapes).toThrow("shapes in the colour of the text");
    }
    expect(() => drawingOf("icons/My Compass.svg", svg('<path d="M0 0"/>'))).toThrow("lower-case");
  });
});
