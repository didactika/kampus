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

/** The dates ahead of the person across everything they follow, for the page of their home. */

import { cache } from "react";

import { optional } from "../../api/server";
import type { Agenda, CalendarItem } from "./types";

/** The most dates a card tells; the calendar has the others. */
const SHOWN = 20;

/** The dates ahead, and the name of the calendar each scope is of. */
export interface DatesAhead {
  readonly items: readonly CalendarItem[];
  /** How many there are, with those that are not told. */
  readonly total: number;
  readonly places: Readonly<Record<string, string>>;
}

/** What the person has in the coming days, the nearest first, read once for a page; nothing for who has no calendar. */
export const datesAhead = cache(async (days: number): Promise<DatesAhead> => {
  const from = new Date();
  const to = new Date(from.getTime() + days * 24 * 3600 * 1000);
  const agenda = await optional<Agenda>(`/calendar/agenda?from=${encodeURIComponent(from.toISOString())}&to=${encodeURIComponent(to.toISOString())}`, { items: [], calendars: [] });
  return {
    items: agenda.items.slice(0, SHOWN),
    total: agenda.items.length,
    places: Object.fromEntries(agenda.calendars.flatMap(({ scope, name }) => (name ? [[scope, name]] : []))),
  };
});
