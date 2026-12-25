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

/** What a report is narrowed by, in its address and to the API. */

import type { ListPage, PageAddress } from "../lists/pages";
import { listAddress } from "../lists/pages";
import type { Report, ReportFilter, ReportPage } from "./types";

/** What may be asked of a report, by its parameter in the address of its page, which is the one of the API. */
export type Choice = "search" | "from" | "to" | "days" | "group" | "activity" | "show";

/** What is asked of a report; what is empty is not. */
export type Choices = Readonly<Record<Choice, string>>;

/** The numbers of days offered, among those a report takes. */
const DAYS = [1, 3, 7, 14, 30, 60, 90, 180, 365] as const;

/** A filter of a report, by its kind. */
export function filterOf<K extends ReportFilter["kind"]>(report: Report, kind: K): Extract<ReportFilter, { readonly kind: K }> | undefined {
  return report.filters.find((filter): filter is Extract<ReportFilter, { readonly kind: K }> => filter.kind === kind);
}

/** `usualOf(report)`: what a report is asked when nobody asks anything. */
export function usualOf(report: Report): Choices {
  return { search: "", from: "", to: "", days: String(filterOf(report, "days")?.default ?? ""), group: "", activity: "", show: "" };
}

/** `takenOf(report, asked)`: what is asked of a report without what it is not narrowed by, such as what an address written by hand says. */
export function takenOf(report: Report, asked: Choices): Partial<Choices> {
  const takes: Readonly<Record<Choice, ReportFilter["kind"]>> = { search: "search", from: "period", to: "period", days: "days", group: "group", activity: "activity", show: "show" };
  return Object.fromEntries(Object.entries(asked).filter(([choice, value]) => value.trim() && filterOf(report, takes[choice as Choice])));
}

/** Whether a report says nothing until something is chosen, such as the activity it is about. */
export function waits(report: Report, asked: Choices): boolean {
  return Boolean(filterOf(report, "activity")?.required) && !asked.activity;
}

/** `daysOf({ kind: "days", min: 1, max: 365, default: 7 }, "10")`: the numbers of days offered, with the one asked for. */
export function daysOf({ min, max, default: usual }: Extract<ReportFilter, { readonly kind: "days" }>, asked: string): readonly number[] {
  const chosen = Number(asked);
  return [...new Set([...DAYS, usual, ...(Number.isInteger(chosen) ? [chosen] : [])])].filter((days) => days >= min && days <= max).sort((a, b) => a - b);
}

/** `reportAddress(scope, report, asked)(50)`: where the first page of a report is read. */
export function reportAddress(scope: string, report: Report, asked: Choices): PageAddress {
  return listAddress(`/reports/scopes/${scope}/reports/${report.code}`, takenOf(report, asked));
}

/** The body of a request about the rows a report is narrowed to. */
export function choicesOf(report: Report, asked: Choices): Readonly<Record<string, string | number>> {
  const { days, ...rest } = takenOf(report, asked);
  return days === undefined ? rest : { ...rest, days: Number(days) };
}

/** The key of the name of a report, `<module>.report.<name>`, by its code, `<module>.<name>`. */
export function textOfReport(code: string): string {
  return decodeURIComponent(code).replace(".", ".report.");
}

/** A page of a report as the lists of the client read one: how many rows it has in all, where that is known. */
export type ReportRows = ListPage & { readonly rows: ReportPage["rows"] };

/** `rowsOf(page)` */
export function rowsOf({ rows, next, total }: ReportPage): ReportRows {
  return typeof total === "number" ? { rows, next, total } : { rows, next, items: rows };
}
