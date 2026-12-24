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


/** The grades of a course as their pages read them: the tree of records, the grades of the report and the exports. */

import type { Schema } from "@kampus/sdk";

/** A grade record of a course. */
export type RecordView = Schema<"Record">;

/** A category of the records of a course. */
export type CategoryView = Schema<"RecordCategory">;

/** A grade of a person in a record. */
export type GradeView = Schema<"Grade">;

/** A row of the grader report. */
export type ReportRow = Schema<"ReportRow">;

/** A page of the grader report. */
export type ReportPage = Schema<"Report">;

/** An export of the grades of a course. */
export type ExportView = Schema<"Export">;

/** The tabs of the page of grades. */
export const GRADE_TABS = ["report", "setup", "scales", "exports"] as const;

/** A tab of the page of grades. */
export type GradeTab = (typeof GRADE_TABS)[number];

/** The ways a category aggregates, in order. */
export const METHODS = ["mean", "weighted_mean", "simple_weighted_mean", "natural", "median", "lowest", "highest", "mode"] as const;

/** The records in the order of the tree: each category's records, then its total, then the course total last. */
export function ordered(records: readonly RecordView[], categories: readonly CategoryView[]): RecordView[] {
  // Keys sort by the code of their characters, capitals first, and not as words of a language.
  const byKey = (a: { readonly sort_key: string }, b: { readonly sort_key: string }) => (a.sort_key < b.sort_key ? -1 : a.sort_key > b.sort_key ? 1 : 0);
  const out: RecordView[] = [];
  const walk = (category: string | null) => {
    for (const record of records.filter((r) => r.category === category && r.kind !== "category_total" && r.kind !== "course_total").sort(byKey)) out.push(record);
    for (const child of categories.filter((c) => c.parent === category).sort(byKey)) {
      walk(child.id);
      const total = records.find((r) => r.kind === "category_total" && r.total_of === child.id);
      if (total) out.push(total);
    }
  };
  walk(null);
  // Categories at the top level of the tree may hang from the category of the course itself.
  const walked = new Set(out);
  for (const record of records) if (!walked.has(record) && record.kind !== "course_total") out.push(record);
  const course = records.find((r) => r.kind === "course_total");
  if (course) out.push(course);
  return out;
}
