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
 * Moments as the fields of a form hold them: a day and time written in the time zone of the reader, and the moment it
 * is, both ways. A field never holds the time in UTC, or each change would move it by the offset of the zone.
 */

const clocks = new Map<string, Intl.DateTimeFormat>();

/** The clock of a time zone, told in parts. */
function clockOf(timeZone: string): Intl.DateTimeFormat {
  const known = clocks.get(timeZone);
  if (known) return known;
  const made = new Intl.DateTimeFormat("en-US", { timeZone, hourCycle: "h23", year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit" });
  clocks.set(timeZone, made);
  return made;
}

/** What the clock of a time zone shows at a moment, as if it were UTC, in milliseconds. */
function shown(moment: number, timeZone: string): number {
  const parts = Object.fromEntries(clockOf(timeZone).formatToParts(moment).map((part) => [part.type, Number(part.value)]));
  return Date.UTC(parts["year"]!, parts["month"]! - 1, parts["day"], parts["hour"], parts["minute"], parts["second"]);
}

/** `momentInput("2030-01-15T09:00:00Z", "Europe/Madrid")`: a moment as the value of a field of a day and time. */
export function momentInput(iso: string | null | undefined, timeZone: string): string {
  const moment = iso ? new Date(iso).getTime() : Number.NaN;
  return Number.isNaN(moment) ? "" : new Date(shown(moment, timeZone)).toISOString().slice(0, 16);
}

/**
 * `momentOf("2030-01-15T10:00", "Europe/Madrid")`: the moment a field of a day and time holds, or null when it holds
 * none. A time a change of clocks skips is the one an hour later; one it repeats, the first.
 */
export function momentOf(value: string, timeZone: string): string | null {
  const written = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2})?$/.test(value) ? Date.parse(`${value}Z`) : Number.NaN;
  if (Number.isNaN(written)) return null;
  const offset = (moment: number) => shown(moment, timeZone) - moment;
  // The offset a day before and a day after are the only two that may hold at that time.
  const before = written - offset(written - 86_400_000);
  const after = written - offset(written + 86_400_000);
  const right = [before, after].sort((a, b) => a - b).find((moment) => shown(moment, timeZone) === written);
  return new Date(right ?? before).toISOString();
}

/** The time zone of this device. */
export function deviceZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
}

/** `zoneChoices("UTC")`: the time zones to choose from, by their names, with the one chosen among them. */
export function zoneChoices(chosen?: string): { readonly value: string; readonly label: string }[] {
  const known = new Set(["UTC", ...(chosen ? [chosen] : []), ...Intl.supportedValuesOf("timeZone")]);
  return [...known].map((value) => ({ value, label: value.replaceAll("_", " ") }));
}

/**
 * A day chosen as such, such as when a course starts, is kept as its midnight in UTC and told with `calendarDay`, the
 * same day wherever it is read: `dayInput` gives the value of its field, `dayStart` and `dayEnd` its first and last
 * second.
 */
export const dayInput = (iso: string | null | undefined): string => iso?.slice(0, 10) ?? "";

/** The first second of the day a field holds, or null when it holds none. */
export const dayStart = (day: string): string | null => (day ? `${day}T00:00:00Z` : null);

/** The last second of the day a field holds, or null when it holds none. */
export const dayEnd = (day: string): string | null => (day ? `${day}T23:59:59Z` : null);

/**
 * `wallClock("2030-01-15T23:30:00Z", "Europe/Madrid")`: a moment as a date whose own fields (its day, its hour) are
 * those a clock of the time zone shows, for what is laid out by days, such as a calendar, whatever the zone of the
 * device.
 */
export function wallClock(moment: string | number | Date, timeZone: string): Date {
  const at = new Date(moment);
  if (Number.isNaN(at.getTime()) || timeZone === deviceZone()) return at;
  const told = new Date(shown(at.getTime(), timeZone));
  return new Date(told.getUTCFullYear(), told.getUTCMonth(), told.getUTCDate(), told.getUTCHours(), told.getUTCMinutes(), told.getUTCSeconds());
}

/** The moment a date of `wallClock` stands for. */
export function fromWallClock(date: Date, timeZone: string): string {
  if (timeZone === deviceZone()) return date.toISOString();
  const told = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate(), date.getHours(), date.getMinutes(), date.getSeconds()));
  return momentOf(told.toISOString().slice(0, 19), timeZone) ?? date.toISOString();
}
