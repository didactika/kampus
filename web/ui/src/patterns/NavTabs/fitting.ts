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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** Which tabs show in the room there is. */

/** A tab with the pixels it takes. */
export interface MeasuredTab {
  readonly id: string;
  readonly width: number;
}

/**
 * `fitting(tabs, 640, 90, false, "grades")`: the tabs that show, in their order. All of them when they fit; otherwise the
 * first ones, leaving room for the menu that holds the rest, with the page open in place of the last one when it is not
 * among them. `always` says that the menu is there anyway.
 */
export function fitting(tabs: readonly MeasuredTab[], room: number, menu: number, always: boolean, current?: string): readonly string[] {
  const whole = tabs.reduce((sum, tab) => sum + tab.width, 0);
  if (whole + (always ? menu : 0) <= room) return tabs.map((tab) => tab.id);
  const open = tabs.find((tab) => tab.id === current);
  let left = room - menu - (open?.width ?? 0);
  const kept = new Set(open ? [open.id] : []);
  for (const tab of tabs) {
    if (tab.id === current) continue;
    if (tab.width > left) break;
    left -= tab.width;
    kept.add(tab.id);
  }
  return tabs.filter((tab) => kept.has(tab.id)).map((tab) => tab.id);
}
