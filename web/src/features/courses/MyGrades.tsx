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

/** The total a person has in each of their courses, each leading to the grades that make it. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import LinearProgress from "@mui/material/LinearProgress";
import Link from "@mui/material/Link";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import NextLink from "next/link";

import { ListToolbar } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { gradeText } from "../course/grades/show";
import { useAddress } from "../lists/useAddress";
import { usePagedRead, type Served } from "../lists/usePagedRead";
import { EmptyState } from "../shell/EmptyState";
import { Failure } from "../shell/Failure";
import { MY_GRADES, myCoursesAddress, readMyGrades, type CourseTotal, type OwnGrades } from "./my-courses";

/** Reads a page with the session of the person. */
const load = (address: string) => readMyGrades(address, browserApi);

/** The props of `MyGrades`. */
export interface MyGradesProps {
  /** The campus whose courses they are. */
  readonly campus: string;
  /** The page the server read with the page of the client. */
  readonly first: Served<OwnGrades>;
}

/** `<MyGrades campus={campus} first={{ address, page }} />` */
export function MyGrades({ campus, first }: MyGradesProps) {
  const { t, number, language } = useI18n();
  const [asked, ask] = useAddress(MY_GRADES);
  const { page, reading, failure, again, pager } = usePagedRead(myCoursesAddress(campus, { ...asked, view: "all", sort: "name" }, language), first, load);
  const told = (total: CourseTotal | undefined) => (total ? gradeText(t, number, total.grade ?? undefined, total.record, { scales: [], letters: total.letters, display: total.display }) : null);

  return (
    <Box aria-busy={reading}>
      {page.total > 0 || asked.q ? <ListToolbar search={asked.q} onSearch={(q) => q !== asked.q && ask({ q })} searchLabel={t("mycourses.search")} filtersLabel={t("catalogue.filters")} resetLabel={t("catalogue.reset")} /> : null}
      <Box sx={{ blockSize: 4, mb: 1 }}>{reading ? <LinearProgress aria-label={t("mycourses.reading")} /> : null}</Box>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <Card>
        {page.items.length === 0 ? (
          <EmptyState icon="grading" message={t(asked.q ? "catalogue.nomatch" : "mycourses.none")} />
        ) : (
          <Table>
            <TableHead>
              <TableRow>
                <TableCell scope="col">{t("mygrades.course")}</TableCell>
                <TableCell scope="col" align="right">
                  {t("mygrades.total")}
                </TableCell>
              </TableRow>
            </TableHead>
            <TableBody>
              {page.items.map(({ course }) => (
                <TableRow key={course.id} hover>
                  <TableCell>
                    <Link component={NextLink} href={`/courses/${course.id}/grades`} variant="subtitle2">
                      {course.full_name}
                    </Link>
                    <Typography variant="body2" color="text.secondary">
                      {course.category.path.join(" / ")}
                    </Typography>
                  </TableCell>
                  <TableCell align="right" sx={{ fontWeight: 600, whiteSpace: "nowrap" }}>
                    {told(page.totals[course.id]) ?? "–"}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </Card>
      {pager}
    </Box>
  );
}
