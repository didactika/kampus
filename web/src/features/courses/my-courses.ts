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
 * The courses of a person as the client asks for them: which ones, in what order, a page at a time, and how far the
 * person has gone in each one of the page.
 */

import type { Schema } from "@kampus/sdk";

import { listAddress, type PageAddress } from "../lists/pages";

/** A course a person takes part in, with where it is in time and the marks they put on it. */
export type MyCourse = Schema<"MyCourse">;

/** The marks a person puts on a course of theirs. */
export type CourseMark = Schema<"CourseMark">;

/** How far a person has gone in a course. */
export type CourseAdvance = Schema<"CourseAdvance">;

/** How many courses each view holds. */
export type MyCoursesCounts = Schema<"MyCoursesCounts">;

/** The views of the courses of a person, in the order they are offered. */
export const MY_VIEWS = ["all", "in_progress", "future", "past", "starred", "put_away"] as const satisfies readonly (keyof MyCoursesCounts)[];

/** A view of the courses of a person. */
export type MyView = (typeof MY_VIEWS)[number];

/** The orders they are offered in. */
export const MY_SORTS = ["name", "newest"] as const;

/** What a person asks of their courses, kept in the address; the usual when the address says nothing. */
export const USUALLY = { q: "", view: "all", sort: "name", as: "grid" } as const satisfies Record<string, string>;

/** What a person asks of the page of their grades. */
export const MY_GRADES = { q: "" } as const satisfies Record<string, string>;

/** What is asked of them. */
export type MyAsked = Readonly<Record<keyof typeof USUALLY, string>>;

/** The view a text names, or that of every course. */
export const viewOf = (code: string | null): MyView => MY_VIEWS.find((view) => view === code) ?? "all";

/** A page of the courses of a person, with how far they have gone in those of the page, by course. */
export interface OwnCourses {
  readonly items: readonly MyCourse[];
  readonly next: string | null;
  readonly total: number;
  readonly counts: MyCoursesCounts;
  readonly advances: Readonly<Record<string, CourseAdvance>>;
}

/** How many courses are asked about at once, so the address stays short. */
const ASKED = 50;

/** Where a page of the courses of a person is read. */
export function myCoursesAddress(campus: string, asked: Pick<MyAsked, "q" | "view" | "sort">, language: string): PageAddress {
  return listAddress(`/courses/campuses/${encodeURIComponent(campus)}/my-courses`, {
    q: asked.q,
    view: viewOf(asked.view),
    sort: MY_SORTS.find((sort) => sort === asked.sort) ?? USUALLY.sort,
    locale: language,
  });
}

/** What reads something of each of some courses, asking for a few at a time. */
export async function ofCourses<T>(api: (address: string) => Promise<readonly T[]>, path: string, courses: readonly string[]): Promise<T[]> {
  const parts = Array.from({ length: Math.ceil(courses.length / ASKED) }, (_, part) => courses.slice(part * ASKED, (part + 1) * ASKED));
  const read = await Promise.all(parts.map((part) => api(`${path}?${part.map((course) => `course=${encodeURIComponent(course)}`).join("&")}`)));
  return read.flat();
}

/** Reads a page of the courses of a person with how far they have gone; a card without its progress is still a card. */
export async function readMyCourses(address: string, api: <T>(address: string) => Promise<T>): Promise<OwnCourses> {
  const page = await api<Schema<"MyCourses">>(address);
  const advances = await ofCourses(
    (path) => api<readonly CourseAdvance[]>(path),
    "/progress/my-courses",
    page.items.map((item) => item.course.id),
  ).catch(() => []);
  return {
    items: page.items,
    next: page.next ?? null,
    total: page.counts[viewOf(new URLSearchParams(address.split("?")[1]).get("view"))],
    counts: page.counts,
    advances: Object.fromEntries(advances.map((advance) => [advance.course, advance])),
  };
}

/** The total of the grades of a person in a course, with how it is shown. */
export type CourseTotal = Schema<"CourseTotal">;

/** A page of the courses of a person with their total in each one that gives one, by course. */
export interface OwnGrades {
  readonly items: readonly MyCourse[];
  readonly next: string | null;
  readonly total: number;
  readonly totals: Readonly<Record<string, CourseTotal>>;
}

/** Reads a page of the courses of a person with the total they have in each. */
export async function readMyGrades(address: string, api: <T>(address: string) => Promise<T>): Promise<OwnGrades> {
  const page = await api<Schema<"MyCourses">>(address);
  const totals = await ofCourses(
    (path) => api<readonly CourseTotal[]>(path),
    "/records/my-courses",
    page.items.map((item) => item.course.id),
  );
  return { items: page.items, next: page.next ?? null, total: page.counts.all, totals: Object.fromEntries(totals.map((total) => [total.course, total])) };
}
