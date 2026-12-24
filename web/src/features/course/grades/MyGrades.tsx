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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The grades of the person in a course: each thing graded, with its range and their grade, and the totals. */

import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Link from "next/link";

import { ScrollRegion } from "@kampus/ui";

import type { Grade } from "../../../api/types";
import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { EmptyState } from "../../shell/EmptyState";
import { PageHeader } from "../../shell/PageHeader";
import { gradeText, type Showing } from "./show";
import type { RecordView } from "./types";

/** The props of `MyGrades`. */
export interface MyGradesProps {
  readonly course: string;
  readonly grades: readonly Grade[];
  /** What the course grades, in the order of its tree. */
  readonly records: readonly RecordView[];
  readonly showing: Showing;
}

/** `<MyGrades course={id} grades={grades} records={ordered} showing={tree} />` */
export function MyGrades({ course, grades, records, showing }: MyGradesProps) {
  const { t, number } = useI18n();
  const own = new Map(grades.map((grade) => [grade.record, grade]));
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("grades.mine")} />
      {records.length ? (
        <ScrollRegion framed label={t("grades.mine")}>
          <Table aria-label={t("grades.mine")}>
            <TableHead>
              <TableRow>
                <TableCell scope="col">{t("grades.record")}</TableCell>
                <TableCell scope="col" align="right">
                  {t("grades.range")}
                </TableCell>
                <TableCell scope="col" align="right">
                  {t("grades.grade")}
                </TableCell>
              </TableRow>
            </TableHead>
            <TableBody>
              {records.map((record) => {
                const total = record.kind.endsWith("total");
                const name = record.kind === "course_total" ? t("grades.course.total") : record.title;
                return (
                  <TableRow key={record.id} hover sx={total ? { bgcolor: "action.hover" } : undefined}>
                    <TableCell component="th" scope="row" sx={{ fontWeight: total ? 700 : 500 }}>
                      {record.course_module ? (
                        <MuiLink component={Link} href={activityHref(course, record.course_module)}>
                          {name}
                        </MuiLink>
                      ) : (
                        name
                      )}
                    </TableCell>
                    <TableCell align="right" sx={{ color: "text.secondary", whiteSpace: "nowrap" }}>
                      {record.grade_type === "value" ? t("grades.range.of", { min: number(record.min), max: number(record.max) }) : "–"}
                    </TableCell>
                    <TableCell align="right" sx={{ fontWeight: 700 }}>
                      {gradeText(t, number, own.get(record.id), record, showing) ?? "–"}
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </ScrollRegion>
      ) : (
        <EmptyState icon="grading" message={t("grades.mine.none")} />
      )}
    </Stack>
  );
}
