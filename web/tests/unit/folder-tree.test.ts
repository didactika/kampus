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

import { type Branch, type Entry, folderOf, iconOf, nameOf, placesFor, treeOf } from "../../../crates/activity/plugins/folder/web/src/tree";

const entry = (path: string, file = false): Entry => ({ id: path, path, file: file ? path : null, media_type: file ? "text/plain" : null, size: file ? 1 : null, created_at: "2026-01-01T00:00:00Z" });
const paths = (branches: readonly Branch[]): readonly unknown[] => branches.map((one) => (one.entry.file ? one.name : [one.name, paths(one.inside)]));

describe("the tree of a folder", () => {
  const entries = [entry("Week 10"), entry("Week 2"), entry("Week 2/b.txt", true), entry("Week 2/Árbol.txt", true), entry("a.txt", true), entry("Week 2/More")];

  it("has at each level the folders before the files, by name as people order them", () => {
    expect(paths(treeOf(entries, "es"))).toEqual([["Week 2", [["More", []], "Árbol.txt", "b.txt"]], ["Week 10", []], "a.txt"]);
  });

  it("offers the folders something may go to: not its own, itself, nor what it has inside", () => {
    expect(placesFor(entries, entries[1]!)).toEqual(["Week 10"]);
    expect(placesFor(entries, entries[2]!)).toEqual(["", "Week 10", "Week 2/More"]);
  });

  it("knows the name and the folder of a path", () => {
    expect([nameOf("a/b/c.txt"), folderOf("a/b/c.txt")]).toEqual(["c.txt", "a/b"]);
    expect([nameOf("c.txt"), folderOf("c.txt")]).toEqual(["c.txt", ""]);
  });

  it("gives each kind of file its icon", () => {
    expect(["image/png", "audio/mpeg", "text/csv", "application/zip", "application/pdf", null].map(iconOf)).toEqual(["image", "play_circle", "table_view", "archive", "description", "description"]);
  });
});
