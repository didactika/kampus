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

/** The rows of a report, a page at a time. */

import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import type { ReactNode } from "react";

import { ScrollRegion } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import type { PageAddress } from "../lists/pages";
import { type Served, usePagedRead } from "../lists/usePagedRead";
import { EmptyState } from "../shell/EmptyState";
import { Failure } from "../shell/Failure";
import { type ReportRows, rowsOf } from "./asked";
import { AMOUNTS, Cell, type CellProps } from "./Cell";
import type { Report, ReportPage } from "./types";

/** Reads a page of a report. */
const load = async (address: string): Promise<ReportRows> => rowsOf(await browserApi<ReportPage>(address));

/** The page of a report nobody read yet, for one that waited for a choice. */
const UNREAD: Served<ReportRows> = { address: "", page: { rows: [], next: null, total: 0 } };

/** The props of `ReportTable`. */
export interface ReportTableProps extends Pick<CellProps, "course" | "accounts"> {
  readonly report: Report;
  readonly address: PageAddress;
  readonly served: Served<ReportRows> | null;
  /** Whether it is narrowed, and so may have rows that are not shown. */
  readonly narrowed: boolean;
  /** What is done with the rows shown, given how many the report has, where that is known. */
  readonly actions?: (rows: number | null) => ReactNode;
}

/** `<ReportTable report={report} address={reportAddress(scope, report, asked)} served={served} narrowed={false} accounts />` */
export function ReportTable({ report, address, served, narrowed, actions, course, accounts }: ReportTableProps) {
  const { t } = useI18n();
  const { page, reading, failure, again, pager } = usePagedRead<ReportRows>(address, served ?? UNREAD, load);
  const name = t(report.text);
  if (failure) return <Failure error={failure as Error} onRetry={again} />;
  if (!page.rows.length && !reading) return <EmptyState icon={report.icon} message={t(narrowed ? "reports.none.found" : "reports.none")} />;
  return (
    <Stack spacing={1.5}>
      {actions?.("total" in page ? page.total : null)}
      <ScrollRegion framed tall label={name} busy={reading}>
        <Table size="small" stickyHeader aria-label={name}>
          <TableHead>
            <TableRow>
              {report.columns.map(({ key, holds }, at) => (
                <TableCell key={key} align={AMOUNTS.includes(holds) ? "right" : "left"} sx={at === 0 ? { position: { sm: "sticky" }, insetInlineStart: 0, zIndex: 3, bgcolor: "background.paper", minInlineSize: 180 } : { minInlineSize: 120 }}>
                  {t(`${report.text}.${key}`)}
                </TableCell>
              ))}
            </TableRow>
          </TableHead>
          <TableBody>
            {page.rows.map((row, line) => (
              <TableRow key={line} hover>
                {report.columns.map(({ key, holds }, at) => {
                  const cell = row[at];
                  const said = cell ? <Cell cell={cell} text={`${report.text}.${key}`} month={holds === "month"} course={course} accounts={accounts} /> : null;
                  return at === 0 ? (
                    <TableCell key={key} component="th" scope="row" sx={{ position: { sm: "sticky" }, insetInlineStart: 0, zIndex: 1, bgcolor: "background.paper", fontWeight: 600 }}>
                      {said}
                    </TableCell>
                  ) : (
                    <TableCell key={key} align={AMOUNTS.includes(holds) ? "right" : "left"}>
                      {said}
                    </TableCell>
                  );
                })}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
    </Stack>
  );
}
