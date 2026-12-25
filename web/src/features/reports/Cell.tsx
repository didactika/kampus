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

"use client";

/** What a cell of a report says, by the kind of what it holds: every report is told with these words and formats. */

import MuiLink from "@mui/material/Link";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import type { ReactNode } from "react";

import { activityHref } from "../../host/activity";
import { useI18n } from "../../i18n/I18nProvider";
import { sizeText } from "../files/upload";
import type { ReportCell } from "./types";

/** The kinds whose cells are read as amounts, one under another. */
export const AMOUNTS: readonly string[] = ["number", "bytes", "share"];

/** The props of `Cell`. */
export interface CellProps {
  readonly cell: ReportCell;
  /** The key of the texts of its column, with which those of its values begin. */
  readonly text: string;
  /** Whether its column holds months, which are told by their first day. */
  readonly month?: boolean;
  /** The course the report is of, for the links to its activities. */
  readonly course?: string | undefined;
  /** Whether the reader opens the accounts of the campus, and so the page of a person. */
  readonly accounts: boolean;
}

/** `<Cell cell={{ kind: "number", number: 3 }} text="users.report.monthly.made" accounts />` */
export function Cell({ cell, text, month = false, course, accounts }: CellProps): ReactNode {
  const { t, language, date, day, calendarDay, number } = useI18n();
  const link = (href: string, name: string) => (
    <MuiLink component={Link} href={href} color="inherit" underline="hover">
      {name}
    </MuiLink>
  );
  switch (cell.kind) {
    case "person": {
      const name = cell.name || t("reports.person.unnamed");
      return accounts ? link(`/admin/people/${cell.account}`, name) : name;
    }
    case "activity":
      return course ? link(activityHref(course, cell.module), cell.title) : cell.title;
    case "course":
      return link(`/courses/${cell.course}`, cell.title);
    case "text":
      return cell.text;
    case "value":
      return t(`${text}.${cell.value}`);
    case "number":
      return number(cell.number);
    case "share":
      return t("reports.share", { done: number(cell.done), of: number(cell.of) });
    case "bytes":
      return sizeText(cell.bytes, language);
    case "day":
      return month ? new Intl.DateTimeFormat(language, { month: "long", year: "numeric", timeZone: "UTC" }).format(new Date(cell.day)) : calendarDay(cell.day);
    case "instant":
      return <span suppressHydrationWarning>{date(cell.at)}</span>;
    case "none_since":
      return (
        <Typography component="span" variant="body2" color="text.secondary" suppressHydrationWarning>
          {t("reports.none_since", { date: day(cell.since) })}
        </Typography>
      );
    default:
      return null;
  }
}
