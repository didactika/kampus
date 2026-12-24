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

/**
 * How often a task is done, told as people say it and kept as the rule the server reads (minute, hour, day of the
 * month, month and day of the week). A rule none of the usual ways tells is `custom`, and is written as it is.
 */

/** The ways a task repeats that a person chooses from. */
export const CADENCES = ["minutes", "hourly", "daily", "weekly", "custom"] as const;

/** A way a task repeats. */
export type Cadence = (typeof CADENCES)[number];

/** How often a task is done, as a form holds it. */
export interface Repeats {
  readonly cadence: Cadence;
  /** Every how many minutes, for `minutes`. */
  readonly every: string;
  /** At which minute of each hour, for `hourly`. */
  readonly minute: string;
  /** At what time, as the field of a time holds it, for `daily` and `weekly`. */
  readonly time: string;
  /** Which day of the week, 0 for Sunday, for `weekly`. */
  readonly weekday: string;
  /** The rule as it is written, for `custom`. */
  readonly rule: string;
}

/** The minutes offered between one time and the next: those an hour holds a whole number of times. */
export const EVERY = ["1", "2", "5", "10", "15", "20", "30"] as const;

/** What the form holds where a rule says nothing of it. */
const USUAL: Repeats = { cadence: "custom", every: "15", minute: "0", time: "03:00", weekday: "0", rule: "" };

const two = (text: string) => text.padStart(2, "0");

/** `repeatsOf("30 3 * * *")`: every day at 03:30. */
export function repeatsOf(cron: string): Repeats {
  const rule = cron.trim().split(/\s+/).join(" ");
  const known = { ...USUAL, rule };
  const [minute = "", hour = "", day, month, weekday = ""] = rule.split(" ");
  if (day !== "*" || month !== "*") return known;
  const whole = (text: string, most: number) => /^\d{1,2}$/.test(text) && Number(text) <= most;
  const every = minute === "*" ? "1" : (/^\*\/(\d+)$/.exec(minute)?.[1] ?? "");
  if (hour === "*" && weekday === "*" && (EVERY as readonly string[]).includes(every)) return { ...known, cadence: "minutes", every };
  if (!whole(minute, 59)) return known;
  if (hour === "*" && weekday === "*") return { ...known, cadence: "hourly", minute: String(Number(minute)) };
  if (!whole(hour, 23)) return known;
  const time = `${two(hour)}:${two(minute)}`;
  if (weekday === "*") return { ...known, cadence: "daily", time };
  return whole(weekday, 7) ? { ...known, cadence: "weekly", time, weekday: String(Number(weekday) % 7) } : known;
}

/** `cronOf({ cadence: "daily", time: "03:30", … })`: the rule, `30 3 * * *`; null when what it needs is not filled in. */
export function cronOf(repeats: Repeats): string | null {
  const minute = Number(repeats.minute);
  const [hour, past] = repeats.time.split(":").map(Number);
  const timed = /^\d{2}:\d{2}/.test(repeats.time);
  switch (repeats.cadence) {
    case "minutes":
      return repeats.every === "1" ? "* * * * *" : `*/${repeats.every} * * * *`;
    case "hourly":
      return /^\d{1,2}$/.test(repeats.minute.trim()) && minute <= 59 ? `${minute} * * * *` : null;
    case "daily":
      return timed ? `${past} ${hour} * * *` : null;
    case "weekly":
      return timed ? `${past} ${hour} * * ${repeats.weekday}` : null;
    default:
      return repeats.rule.trim() || null;
  }
}

/** `weekdayName("es", "1")`: the name of a day of the week, 0 for Sunday, in a language. */
export function weekdayName(language: string, weekday: string): string {
  // 4 January 1970 was a Sunday.
  return new Intl.DateTimeFormat(language, { weekday: "long", timeZone: "UTC" }).format(new Date(Date.UTC(1970, 0, 4 + Number(weekday))));
}
