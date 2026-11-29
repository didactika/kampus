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
 * The days a calendar shows and the rule of an entry that repeats: the weeks of a month, a week and the days of an
 * agenda in the reader's own time, and a recurrence written and read as the server keeps it.
 */

/** The layouts of a calendar. */
export const LAYOUTS = ["month", "week", "agenda"] as const;

/** A layout of a calendar. */
export type CalendarLayout = (typeof LAYOUTS)[number];

/** How often an entry repeats; never when empty. */
export const REPEATS = ["", "daily", "weekly", "monthly", "yearly"] as const;

/** How often an entry repeats. */
export type Repeat = (typeof REPEATS)[number];

/** The days an agenda shows. */
export const AGENDA_DAYS = 30;

/** A day at its first moment, in the reader's time. */
export function startOfDay(date: Date): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate());
}

/** A day some days after another. */
export function addDays(date: Date, days: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + days);
}

/** The first day of the week of a day; `first` is the day weeks start on, 0 for Sunday to 6 for Saturday. */
export function startOfWeek(date: Date, first: number): Date {
  return addDays(date, -((date.getDay() - first + 7) % 7));
}

/** The day weeks start on in a language: Monday unless its region starts them on another day. */
export function firstDayOf(language: string): number {
  try {
    const locale = new Intl.Locale(language) as Intl.Locale & { readonly weekInfo?: { readonly firstDay: number }; getWeekInfo?: () => { readonly firstDay: number } };
    const info = locale.getWeekInfo ? locale.getWeekInfo() : locale.weekInfo;
    return info ? info.firstDay % 7 : 1;
  } catch {
    return 1;
  }
}

/** The key of a day, as `2030-01-15`, in the reader's time. */
export function dayKey(date: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** The day of a key, at its first moment in the reader's time; today for a key that is not one. */
export function dayOf(key: string | null | undefined, today = new Date()): Date {
  const parts = /^(\d{4})-(\d{2})-(\d{2})$/.exec(key ?? "");
  if (!parts) return startOfDay(today);
  const date = new Date(Number(parts[1]), Number(parts[2]) - 1, Number(parts[3]));
  return Number.isNaN(date.getTime()) ? startOfDay(today) : date;
}

/** The days a layout shows around a day: whole weeks for a month, a week, or the days ahead of an agenda. */
export function daysOf(layout: CalendarLayout, anchor: Date, first: number): Date[] {
  if (layout === "agenda") return Array.from({ length: AGENDA_DAYS }, (_, i) => addDays(startOfDay(anchor), i));
  if (layout === "week") {
    const start = startOfWeek(anchor, first);
    return Array.from({ length: 7 }, (_, i) => addDays(start, i));
  }
  const start = startOfWeek(new Date(anchor.getFullYear(), anchor.getMonth(), 1), first);
  const last = new Date(anchor.getFullYear(), anchor.getMonth() + 1, 0);
  const weeks = Math.ceil((Math.round((startOfDay(last).getTime() - start.getTime()) / 86_400_000) + 1) / 7);
  return Array.from({ length: weeks * 7 }, (_, i) => addDays(start, i));
}

/** The day a layout moves to, a step back or ahead. */
export function step(layout: CalendarLayout, anchor: Date, by: number): Date {
  if (layout === "month") return new Date(anchor.getFullYear(), anchor.getMonth() + by, 1);
  return addDays(anchor, by * (layout === "week" ? 7 : AGENDA_DAYS));
}

/** The days an item falls on among some days: every day from its start to its end, an end at midnight left out. */
export function daysWith(starts: Date, ends: Date | null, days: readonly Date[]): string[] {
  const until = ends && ends.getTime() > starts.getTime() ? new Date(ends.getTime() - 1) : starts;
  return days.filter((day) => day.getTime() <= until.getTime() && addDays(day, 1).getTime() > starts.getTime()).map(dayKey);
}

/** The rule of an entry that repeats, as the server keeps it; none for one that does not. */
export function ruleOf(repeat: Repeat, until: string): string | null {
  if (!repeat) return null;
  const end = /^(\d{4})-(\d{2})-(\d{2})$/.exec(until);
  return `FREQ=${repeat.toUpperCase()}${end ? `;UNTIL=${end[1]}${end[2]}${end[3]}` : ""}`;
}

/** How often a rule repeats and until which day, for the form; a rule with more than that keeps its text. */
export function readRule(rule: string | null | undefined): { readonly repeat: Repeat; readonly until: string; readonly simple: boolean } {
  if (!rule) return { repeat: "", until: "", simple: true };
  const parts = new Map(rule.split(";").map((part) => part.split("=") as [string, string]));
  const repeat = (parts.get("FREQ") ?? "").toLowerCase() as Repeat;
  const end = /^(\d{4})(\d{2})(\d{2})/.exec(parts.get("UNTIL") ?? "");
  const known = [...parts.keys()].every((key) => key === "FREQ" || key === "UNTIL");
  return { repeat: REPEATS.includes(repeat) ? repeat : "", until: end ? `${end[1]}-${end[2]}-${end[3]}` : "", simple: known && REPEATS.includes(repeat) };
}

/** A moment as the value of a field of date and time, in the reader's time. */
export function toLocalInput(date: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `${dayKey(date)}T${two(date.getHours())}:${two(date.getMinutes())}`;
}
