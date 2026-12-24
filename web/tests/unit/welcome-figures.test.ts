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

/** The figures of the welcome: those of the person, or those of the catalogue for who is in no course. */

import { describe, expect, it } from "vitest";

import { figuresOf } from "../../../crates/widget/plugins/welcome/web/src/figures";

/** The name and the value of each figure. */
const told = (known: Parameters<typeof figuresOf>[0]) => figuresOf(known).map(({ label, value, href }) => [label, value, href]);

describe("the figures of the welcome", () => {
  it("are the courses in progress, the dates ahead and what is unread of whoever takes part in a course", () => {
    expect(told({ inProgress: 0, dates: 2, unread: 3 })).toEqual([
      ["stats.inprogress", 0, "/my-courses?view=in_progress"],
      ["card.upcoming", 2, "/calendar"],
      ["stats.unread", 3, "/notifications"],
    ]);
  });

  it("are those of the catalogue for whoever takes part in none, without the categories it does not tell", () => {
    expect(told({ catalogue: { courses: 28, categories: 6 }, unread: 0 }).map(([label]) => label)).toEqual(["stats.courses", "stats.categories", "stats.unread"]);
    expect(told({ catalogue: { courses: 28, categories: null }, unread: null })).toEqual([["stats.courses", 28, "/courses"]]);
  });
});
