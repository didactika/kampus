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
// @package   kampus-activity-folder
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The tree of a folder, made of the paths of what is inside. */

import type { Schema } from "@kampus/sdk";

/** A file or a folder inside, as the API answers it. */
export type Entry = Schema<"ActivityFolderEntry">;

/** A file or a folder with what is inside of it. */
export interface Branch {
  readonly entry: Entry;
  /** Its name, the last of its path. */
  readonly name: string;
  /** What it has inside; nothing for a file. */
  readonly inside: readonly Branch[];
}

/** The path of the folder something is in; empty at the first level. */
export const folderOf = (path: string): string => path.slice(0, Math.max(0, path.lastIndexOf("/")));

/** The name of something, without the folders it is in. */
export const nameOf = (path: string): string => path.slice(path.lastIndexOf("/") + 1);

/** The tree of a folder: at each level its folders and then its files, by name as people order them (2 before 10). */
export function treeOf(entries: readonly Entry[], language: string): readonly Branch[] {
  const order = new Intl.Collator(language, { numeric: true, sensitivity: "base" });
  const inside = new Map<string, Entry[]>();
  for (const entry of entries) {
    const folder = folderOf(entry.path);
    const there = inside.get(folder);
    if (there) there.push(entry);
    else inside.set(folder, [entry]);
  }
  const level = (folder: string): readonly Branch[] =>
    (inside.get(folder) ?? [])
      .map((entry) => ({ entry, name: nameOf(entry.path), inside: entry.file ? [] : level(entry.path) }))
      .sort((a, b) => Number(Boolean(a.entry.file)) - Number(Boolean(b.entry.file)) || order.compare(a.name, b.name));
  return level("");
}

/** The folders something may go to: every one but where it is, itself and those inside of it. */
export function placesFor(entries: readonly Entry[], moved: Entry): readonly string[] {
  const folders = ["", ...entries.filter((one) => !one.file).map((one) => one.path)];
  return folders.filter((folder) => folder !== folderOf(moved.path) && folder !== moved.path && !folder.startsWith(`${moved.path}/`));
}

/** The icon of a file by its media type. */
export function iconOf(type: string | null | undefined): string {
  const media = type ?? "";
  if (media.startsWith("image/")) return "image";
  if (media.startsWith("video/") || media.startsWith("audio/")) return "play_circle";
  if (/spreadsheet|excel|csv/.test(media)) return "table_view";
  if (/zip|compressed|x-tar|x-7z|x-rar/.test(media)) return "archive";
  return "description";
}
