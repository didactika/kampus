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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What the pages of an assignment share: what they read, where, and how where some work stands is told. */

import type { Schema } from "@kampus/sdk";
import type { StatusTone } from "@kampus/ui";
import { listAddress, type PageAddress } from "@kampus/web/host/lists";

/** An assignment as the person finds it. */
export type Assignment = Schema<"ActivityAssignmentAssignment">;

/** What it asks for. */
export type Rules = Schema<"ActivityAssignmentRules">;

/** The work of whoever reads it. */
export type Mine = Schema<"ActivityAssignmentMine">;

/** The grade they were given. */
export type Given = Schema<"ActivityAssignmentGiven">;

/** A file handed in or given back. */
export type HandedFile = Schema<"ActivityAssignmentHandedInFile">;

/** A page of the people of an assignment. */
export type Workers = Schema<"ActivityAssignmentWorkers">;

/** One of them. */
export type Worker = Schema<"ActivityAssignmentWorker">;

/** How everybody stands. */
export type Counts = Schema<"ActivityAssignmentCounts">;

/** The work of a person, for whoever looks at it. */
export type Reviewing = Schema<"ActivityAssignmentReviewing">;

/** What comes before and after it in the list. */
export type Around = Schema<"ActivityAssignmentAround">;

/** The dates of one person, instead of those of the assignment. */
export type OwnDates = Schema<"ActivityAssignmentOwnDates">;

/** The dates of the assignment as they apply to somebody. */
export type Dates = Partial<Record<"opens_at" | "due_at" | "cutoff_at" | "closes_at", string | null>>;

/** What the list of the work of everybody shows when nobody asks anything. */
export const EVERYBODY = { q: "", show: "all", group: "", order: "name" } as const;

/** What is asked of that list. */
export type Asked = Readonly<Record<keyof typeof EVERYBODY, string>>;

/** The points the list may be asked for, in the order they are offered. */
export const SHOWN = ["all", "to_grade", "graded", "handed_in", "late", "returned", "missing"] as const;

/** What the API is asked for, by the words of the address of the page. */
const query = ({ q, show, group, order }: Asked) => ({ search: q, group, standing: show === "all" ? undefined : show, order: order === "name" ? undefined : order });

/** Where the pages of the list are read. */
export const submissionsAddress = (module: string, asked: Asked): PageAddress => listAddress(`/activity_assignment/assignments/${module}/submissions`, query(asked));

/** Where something of the list as it was asked for is read: `archive`, `sheet`, or what comes before and after a piece of work. */
export function ofListAddress(module: string, what: string, asked: Asked, more: Readonly<Record<string, string>> = {}): string {
  const params = new URLSearchParams(more);
  for (const [name, value] of Object.entries(query(asked))) if (value?.trim()) params.set(name, value.trim());
  const text = params.toString();
  return `/activity_assignment/assignments/${module}/submissions/${what}${text ? `?${text}` : ""}`;
}

/** `submissionsHref(list, asked, key)`: the address of the page of the list as it was asked for or, with the key of somebody, of their work in it. */
export function submissionsHref(list: string, asked: Partial<Asked> = {}, person?: string): string {
  const params = new URLSearchParams();
  for (const [name, usual] of Object.entries(EVERYBODY)) {
    const value = asked[name as keyof Asked];
    if (value && value !== usual) params.set(name, value);
  }
  if (person) params.set("person", person);
  const text = params.toString();
  return text ? `${list}?${text}` : list;
}

/** Where some work stands, as people read it. */
export type Standing = "none" | "missing" | "draft" | "submitted" | "late" | "returned" | "graded" | "to_grade";

/** How much each one stands out. */
export const STANDING_TONES: Readonly<Record<Standing, StatusTone>> = {
  none: "neutral",
  missing: "danger",
  draft: "info",
  submitted: "success",
  late: "warning",
  returned: "warning",
  graded: "success",
  to_grade: "warning",
};

/** `ownStanding(mine)`: where the work of whoever reads the assignment stands. */
export function ownStanding({ work, closed, grade }: Pick<Mine, "work" | "closed" | "grade">): Standing {
  if (grade && work?.state !== "returned") return "graded";
  if (work?.state === "submitted") return work.late ? "late" : "submitted";
  if (closed === "ended") return "missing";
  return work ? work.state : "none";
}

/** `standingOf(worker)`: where the work of somebody stands, for whoever looks at it. */
export function standingOf({ state, to_grade, graded_at }: Pick<Worker, "state" | "to_grade"> & { readonly graded_at?: string | null }): Standing {
  if (state === "returned") return "returned";
  if (to_grade) return "to_grade";
  if (graded_at) return "graded";
  return state ?? "none";
}

/** Whether a moment passed; one that is not there never does. */
export const isPast = (moment: string | null | undefined): boolean => Boolean(moment && new Date(moment).getTime() <= Date.now());

/** `datesIn(module.settings)`: the dates of an assignment itself, from its settings. */
export function datesIn(settings: Readonly<Record<string, unknown>>): Dates {
  const of = (key: string) => (typeof settings[key] === "string" && settings[key] ? settings[key] : null);
  return { due_at: of("due_at"), cutoff_at: of("cutoff_at") };
}

/** `ownOnes(written, dates)`: of the dates written for somebody, those that are not as in the assignment. */
export function ownOnes(written: Pick<Dates, "due_at" | "cutoff_at">, dates: Dates): Pick<OwnDates, "due_at" | "cutoff_at"> {
  const own = (key: "due_at" | "cutoff_at") => (written[key] && Date.parse(written[key]) !== Date.parse(dates[key] ?? "") ? written[key] : null);
  return { due_at: own("due_at"), cutoff_at: own("cutoff_at") };
}

/** How much is left until a moment, in the largest unit that tells it; none once it passed. */
export function timeLeft(until: string, now: number): { readonly unit: "days" | "hours" | "minutes"; readonly n: number } | null {
  const minutes = Math.floor((new Date(until).getTime() - now) / 60_000);
  if (minutes < 0) return null;
  if (minutes < 60) return { unit: "minutes", n: Math.max(1, minutes) };
  if (minutes < 48 * 60) return { unit: "hours", n: Math.floor(minutes / 60) };
  return { unit: "days", n: Math.floor(minutes / (24 * 60)) };
}

/** `wordsIn("<p>Two words</p>")`: how many words a text with format has. */
export function wordsIn(html: string): number {
  const text = html
    .replace(/<\/(p|li|blockquote|pre)>|<br\s*\/?>/g, " ")
    .replace(/<[^>]*>/g, "")
    .replace(/&nbsp;|\u00a0/g, " ");
  return text.split(/\s+/).filter(Boolean).length;
}

/** Whether the name of a file ends as one of some kinds; any does without them. */
export function isOf(name: string, kinds: readonly string[]): boolean {
  const end = name.includes(".") ? name.slice(name.lastIndexOf(".") + 1).toLowerCase() : "";
  return kinds.length === 0 || kinds.includes(end);
}

/** What keeps some work from being handed in, the first thing found. */
export type Lack = "sending" | "empty" | "words" | "files" | "declaration";

/** `lackOf(rules, work, sending)`: why some work cannot be handed in as it is; nothing when it can. */
export function lackOf(rules: Rules, work: { readonly text: string; readonly files: readonly unknown[]; readonly declared: boolean }, sending: number): Lack | null {
  if (sending > 0) return "sending";
  const words = rules.text ? wordsIn(work.text) : 0;
  if (words === 0 && work.files.length === 0) return "empty";
  if (rules.max_words && words > rules.max_words) return "words";
  if (work.files.length > rules.max_files) return "files";
  return rules.asks_declaration && !work.declared ? "declaration" : null;
}
