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

/** What the calendar of the client reads and tells: its items, the calendars a person follows, and how each is told. */

import type { Schema } from "@kampus/sdk";

/** One thing a calendar shows. */
export type CalendarItem = Schema<"Item">;
/** What a person sees in a window across the calendars they follow. */
export type Agenda = Schema<"Agenda">;
/** A calendar a person follows. */
export type Followed = Schema<"Followed">;
/** An entry, as whoever changes it reads it. */
export type CalendarEntry = Schema<"Entry">;
/** A personal feed. */
export type Feed = Schema<"Feed">;
/** A calendar of another system shown in a calendar. */
export type Subscription = Schema<"Subscription">;

/** The key of the person's own calendar among the calendars they follow. */
export const OWN = "own";

/** The colours calendars are told by, in the order they are given out. */
const COLOURS = ["primary.main", "info.main", "success.main", "warning.main", "secondary.main"] as const;

/** The key of the calendar an item belongs to. */
export function calendarOf(item: CalendarItem): string {
  return item.scope ?? OWN;
}

/** The colour of a calendar, by its place among the calendars followed; the person's own comes first. */
export function colourOf(key: string, calendars: readonly Followed[]): string {
  const index = key === OWN ? 0 : calendars.findIndex((c) => c.scope === key) + 1;
  return COLOURS[Math.max(0, index) % COLOURS.length] ?? COLOURS[0];
}

/** The key of an item among the items of a window. */
export function keyOf(item: CalendarItem): string {
  return `${item.kind}:${item.entry ?? item.course_module ?? item.title}:${item.occurrence ?? item.starts_at}`;
}

/** A course whose calendar is shown alone. */
export interface CourseCalendar {
  readonly id: string;
  readonly scope: string;
  readonly name: string;
  /** Whether the person may add entries to it. */
  readonly manages: boolean;
}
