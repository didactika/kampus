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
 * What the form of an entry holds, and how it becomes what the server keeps: days for an entry that lasts whole days,
 * moments for the others, both as a clock of the time zone of the reader shows them.
 */

import { fromWallClock, wallClock } from "../../i18n/moments";
import { addDays, dayKey, dayOf, readRule, ruleOf, toLocalInput, type Repeat } from "./dates";
import { OWN, type CalendarEntry, type CalendarItem } from "./types";

/** What is being written: a new entry, an entry as a whole, or one occurrence of an entry that repeats. */
export type DraftKind = "new" | "entry" | "occurrence";

/** What the form of an entry holds. */
export interface Draft {
  readonly kind: DraftKind;
  /** The entry, when it exists. */
  readonly entry: string | null;
  /** The version it was read at. */
  readonly version: number | null;
  /** When the rule starts the occurrence being changed. */
  readonly occurrence: string | null;
  /** The calendar it goes in: a scope, or the person's own. */
  readonly calendar: string;
  readonly title: string;
  readonly description: string;
  readonly allDay: boolean;
  /** The start: a day for an entry of whole days, a day and time otherwise. */
  readonly starts: string;
  /** The end: its last day for an entry of whole days, a day and time otherwise. */
  readonly ends: string;
  readonly repeat: Repeat;
  /** The last day it repeats, or none. */
  readonly until: string;
  /** A rule the form does not write, kept as it is. */
  readonly rule: string | null;
  /** The group of the course it is for, kept as it is. */
  readonly group: string | null;
}

/** A new entry of an hour on a day, starting at nine or at the next hour of today. */
export function draftOfNew(day: Date, calendar: string, now = new Date()): Draft {
  const today = dayKey(day) === dayKey(now);
  const starts = new Date(day.getFullYear(), day.getMonth(), day.getDate(), today ? Math.min(23, now.getHours() + 1) : 9);
  const ends = new Date(starts.getTime() + 3_600_000);
  return { kind: "new", entry: null, version: null, occurrence: null, calendar, title: "", description: "", allDay: false, starts: toLocalInput(starts), ends: toLocalInput(ends), repeat: "", until: "", rule: null, group: null };
}

/** The start and the end of something for the form. */
function span(startsAt: string, endsAt: string, allDay: boolean, timeZone: string): { readonly starts: string; readonly ends: string } {
  const starts = wallClock(startsAt, timeZone);
  const ends = wallClock(endsAt, timeZone);
  if (!allDay) return { starts: toLocalInput(starts), ends: toLocalInput(ends) };
  return { starts: dayKey(starts), ends: dayKey(new Date(Math.max(starts.getTime(), ends.getTime() - 1))) };
}

/** An entry as the form changes it. */
export function draftOfEntry(entry: CalendarEntry, timeZone: string): Draft {
  const rule = readRule(entry.recurrence);
  return {
    kind: "entry",
    entry: entry.id,
    version: entry.version,
    occurrence: null,
    calendar: entry.scope ?? OWN,
    title: entry.title,
    description: entry.description ?? "",
    allDay: entry.all_day,
    ...span(entry.starts_at, entry.ends_at, entry.all_day, timeZone),
    repeat: rule.repeat,
    until: rule.until,
    rule: rule.simple ? null : (entry.recurrence ?? null),
    group: entry.group ?? null,
  };
}

/** One occurrence of an entry that repeats as the form changes it. */
export function draftOfOccurrence(item: CalendarItem, timeZone: string): Draft {
  return {
    kind: "occurrence",
    entry: item.entry ?? null,
    version: null,
    occurrence: item.occurrence ?? null,
    calendar: item.scope ?? OWN,
    title: item.title,
    description: "",
    allDay: item.all_day,
    ...span(item.starts_at, item.ends_at ?? item.starts_at, item.all_day, timeZone),
    repeat: "",
    until: "",
    rule: null,
    group: null,
  };
}

/** When a draft starts and ends, as its fields have it, or none when they do not hold it. */
export function momentsOf(draft: Draft): { readonly starts: Date; readonly ends: Date } | null {
  const starts = draft.allDay ? dayOf(draft.starts, new Date(Number.NaN)) : new Date(draft.starts);
  const last = draft.allDay ? dayOf(draft.ends, new Date(Number.NaN)) : new Date(draft.ends);
  if (Number.isNaN(starts.getTime()) || Number.isNaN(last.getTime())) return null;
  return { starts, ends: draft.allDay ? addDays(last, 1) : last };
}

/** Whether a draft may be saved: it has a title, and it ends after it starts. */
export function complete(draft: Draft): boolean {
  const moments = momentsOf(draft);
  return draft.title.trim().length > 0 && moments !== null && moments.ends.getTime() > moments.starts.getTime();
}

/** The moments a draft starts and ends at in a time zone, as the server takes them. */
export function instantsOf(draft: Draft, timeZone: string): { readonly starts_at: string; readonly ends_at: string } | null {
  const moments = momentsOf(draft);
  return moments && { starts_at: fromWallClock(moments.starts, timeZone), ends_at: fromWallClock(moments.ends, timeZone) };
}

/** The fields of an entry as the server takes them, in a time zone. */
export function fieldsOf(draft: Draft, timeZone: string): Record<string, unknown> | null {
  const moments = instantsOf(draft, timeZone);
  if (!moments) return null;
  return {
    title: draft.title.trim(),
    description: draft.description.trim() || null,
    ...moments,
    all_day: draft.allDay,
    time_zone: timeZone,
    recurrence: draft.rule ?? ruleOf(draft.repeat, draft.until),
    group: draft.group,
  };
}

/** The last day a draft with times takes: one that ends at midnight does not take the day that begins then. */
function lastDayOf(draft: Draft): string {
  const moments = momentsOf(draft);
  return moments ? dayKey(new Date(Math.max(moments.starts.getTime(), moments.ends.getTime() - 1))) : draft.ends.slice(0, 10);
}

/** A draft whose days or moments follow whether it lasts whole days. */
export function withAllDay(draft: Draft, allDay: boolean): Draft {
  if (allDay === draft.allDay) return draft;
  if (allDay) return { ...draft, allDay, starts: draft.starts.slice(0, 10), ends: lastDayOf(draft) };
  return { ...draft, allDay, starts: `${draft.starts}T09:00`, ends: `${draft.ends}T10:00` };
}
