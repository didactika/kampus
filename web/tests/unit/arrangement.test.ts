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

/** The widgets of a page while a person arranges it and the server renders it again. */

import { describe, expect, it } from "vitest";

import type { Placement } from "../../src/api/types";
import { agrees, filled, keyed, type Arranged, type PlacedWidget } from "../../src/features/layouts/arrangement";

/** A widget placed on a row. */
const placed = (widget: string, y: number, settings: Record<string, unknown> = {}): Placement =>
  ({ widget, x: 0, y, w: 4, h: 2, pinned: false, locked: false, held: false, grows: false, settings, permission: null }) as Placement;

/** A widget rendered by the server. */
const rendered = (placement: Placement, node = `${placement.widget} rendered`): PlacedWidget => ({ placement, node });

/** Keys from a number on. */
const from = (n: number) => () => n++;

describe("a page rendered again while it is arranged", () => {
  const page = [rendered(placed("welcome", 0)), rendered(placed("text", 2, { text: "a" })), rendered(placed("text", 4, { text: "b" }))];

  it("keeps the key of every widget, so none starts again", () => {
    const first = keyed(page, [], from(1));
    expect(first.map((one) => one.key)).toEqual([1, 2, 3]);
    const again = keyed([page[2]!, page[0]!, page[1]!, rendered(placed("calendar", 6))], first, from(4));
    expect(again.map((one) => one.key)).toEqual([3, 1, 2, 4]);
  });

  it("knows whether the server already has what the person arranged, whatever the order", () => {
    const items = keyed(page, [], from(1));
    expect(agrees(items, [...page].reverse())).toBe(true);
    const moved: Arranged[] = items.map((one) => (one.key === 1 ? { ...one, placement: { ...one.placement, x: 6 } } : one));
    expect(agrees(moved, page)).toBe(false);
  });

  it("shows what the server rendered for a widget just added, and leaves the others as they are", () => {
    const items: Arranged[] = [{ key: 1, placement: placed("welcome", 0), node: "mine" }, { key: 9, placement: placed("calendar", 2), node: null }];
    const answer = keyed([rendered(placed("welcome", 0), "theirs"), rendered(placed("calendar", 2))], [], from(20));
    expect(filled(items, answer).map((one) => one.node)).toEqual(["mine", "calendar rendered"]);
  });
});
