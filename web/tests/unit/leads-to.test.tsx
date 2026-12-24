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

/** Where a click leads within the client: what the line of the bar and the guard of unsaved changes follow. */

import { describe, expect, it } from "vitest";

import { leadsTo } from "../../src/features/shell/leads-to";

const HERE = { href: "https://campus.example.org/courses/1?tab=a", origin: "https://campus.example.org", pathname: "/courses/1", search: "?tab=a" };

/** A click on what is inside a link. */
function click(link: Partial<HTMLAnchorElement>, held: Partial<MouseEvent> = {}): string | null {
  const anchor = Object.assign(document.createElement("a"), link);
  const inside = anchor.appendChild(document.createElement("span"));
  return leadsTo({ button: 0, metaKey: false, ctrlKey: false, shiftKey: false, altKey: false, target: inside, ...held }, HERE);
}

describe("where a click leads", () => {
  it("is the address of the link, from anything inside it", () => {
    expect(click({ href: "https://campus.example.org/courses/2?tab=b#top" })).toBe("/courses/2?tab=b#top");
  });

  it("is nowhere for a link that opens another window, downloads, leaves the client or is of a file", () => {
    expect(click({ href: "https://campus.example.org/courses/2", target: "_blank" })).toBeNull();
    expect(click({ href: "https://campus.example.org/courses/2", download: "x" })).toBeNull();
    expect(click({ href: "https://example.org/courses/2" })).toBeNull();
    expect(click({ href: "https://campus.example.org/api/v1/files/content/1" })).toBeNull();
    expect(click({ href: "https://campus.example.org/courses/2" }, { ctrlKey: true })).toBeNull();
  });

  it("is nowhere for a link to the page open, or a click on no link", () => {
    expect(click({ href: "https://campus.example.org/courses/1?tab=a#content" })).toBeNull();
    expect(leadsTo({ button: 0, metaKey: false, ctrlKey: false, shiftKey: false, altKey: false, target: document.createElement("p") }, HERE)).toBeNull();
  });
});
