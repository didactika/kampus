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

"use client";

/**
 * The people of an assignment by name, a page at a time, each with where their work stands, when they handed it in, what
 * it has and its grade: found by their name, their group or that point, and opened to be read and graded. Whoever grades
 * writes grades in the list too, or in a sheet that goes out and comes back, and takes the work of all in one file.
 */

import Box from "@mui/material/Box";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import TableSortLabel from "@mui/material/TableSortLabel";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useState } from "react";

import { Button, ListToolbar, PillSelect, ScrollRegion, SelectField, StatusBadge } from "@kampus/ui";
import { Failure, ItemMenu, type Served, useAddress, useI18n, usePagedRead, useViewing } from "@kampus/web/host/client";

import { type Dates, EVERYBODY, ofListAddress, type Rules, SHOWN, STANDING_TONES, standingOf, submissionsAddress, submissionsHref, type Worker, type Workers } from "./assignment";
import { OwnDatesNote } from "./OwnDatesNote";
import { SheetDialog } from "./SheetDialog";
import { useOwnDates } from "./useOwnDates";
import { useQuickGrades } from "./useQuickGrades";

/** The props of `Submissions`. */
export interface SubmissionsProps {
  /** The address of the page. */
  readonly list: string;
  readonly module: string;
  readonly rules: Rules;
  /** Whether they grade. */
  readonly grades: boolean;
  /** The dates of the assignment itself, and whether they may give somebody others. */
  readonly dates: Dates;
  readonly moves: boolean;
  /** Who looks at it, who grades no work of their own. */
  readonly own: string | null;
  /** The first page of the people the address asks for. */
  readonly people: Served<Workers>;
  /** The first work that waits for a grade, for whoever grades. */
  readonly first: string | null;
  /** The groups of the course. */
  readonly groups: readonly { readonly id: string; readonly name: string }[];
}

/** Saves a file of the API; one that cannot be made leaves the page as it is. */
function save(address: string) {
  const link = Object.assign(document.createElement("a"), { href: `/api/v1${address}`, download: "" });
  link.click();
}

/** `<Submissions list={address} module={id} rules={rules} grades own={account} people={{ address, page }} first={key} groups={groups} />` */
export function Submissions({ list, module, rules, grades, dates, moves, own, people, first, groups }: SubmissionsProps) {
  const { t, date, number } = useI18n();
  const [asked, ask] = useAddress(EVERYBODY);
  const { page, reading, failure, again, pager } = usePagedRead(submissionsAddress(module, asked), people);
  const { counts } = page;
  const viewing = useViewing();
  const max = rules.max_grade;
  const quick = useQuickGrades(module, max ?? 0, page.items);
  const others = useOwnDates(module, dates, moves);
  const [bringing, setBringing] = useState(false);
  const grading = grades && Boolean(max) && !viewing;
  const decimals = number(0.5).includes(",") ? "comma" : "point";
  const sorted = (order: string, label: string) => (
    <TableSortLabel active={asked.order === order} direction="asc" onClick={() => ask({ order })}>
      {label}
    </TableSortLabel>
  );
  const contents = (one: Worker) => [one.words ? t("activity_assignment.words", { n: one.words }) : "", one.files ? t("activity_assignment.files.count", { n: one.files }) : ""].filter(Boolean).join(" · ");
  const wide = { display: { xs: "none", md: "table-cell" } } as const;
  return (
    <Box>
      <ListToolbar
        search={asked.q}
        onSearch={(q) => ask({ q })}
        searchLabel={t("activity_assignment.search")}
        filtersLabel={t("activity_assignment.filters")}
        resetLabel={t("activity_assignment.filters.reset")}
        onReset={() => ask({ group: "" })}
        activeFilters={asked.group ? 1 : 0}
        filters={
          groups.length ? (
            <SelectField label={t("activity_assignment.group")} value={asked.group} onChange={(group) => ask({ group })} options={[{ value: "", label: t("activity_assignment.group.all") }, ...groups.map((group) => ({ value: group.id, label: group.name }))]} />
          ) : null
        }
        view={
          <PillSelect label={t("activity_assignment.show")} icon="filter_list" value={asked.show} onChange={(show) => ask({ show })} options={SHOWN.map((value) => ({ value, label: t(`activity_assignment.show.${value}`) }))} />
        }
        actions={
          <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
            {first ? (
              <Button component={Link} href={submissionsHref(list, { show: "to_grade" }, first)} variant="filled" icon="grading">
                {t("activity_assignment.grade.go")}
              </Button>
            ) : null}
            <ItemMenu
              label={t("activity_assignment.more")}
              actions={[
                counts.handed_in > 0 && { label: t("activity_assignment.archive"), icon: "folder_zip", onSelect: () => save(ofListAddress(module, "archive", asked)) },
                { label: t("activity_assignment.sheet.out"), icon: "download", onSelect: () => save(ofListAddress(module, "sheet", asked, { decimals })) },
                grading && { label: t("activity_assignment.sheet.in"), icon: "upload_file", onSelect: () => setBringing(true) },
              ]}
            />
          </Stack>
        }
      />
      <Stack spacing={2}>
        <Stack direction="row" useFlexGap sx={{ alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 1 }}>
          <Typography variant="body2" color="text.secondary">
            {t("activity_assignment.counts", { done: number(counts.handed_in), total: number(counts.expected), waiting: number(counts.to_grade) })}
          </Typography>
          {grading && !quick.open ? (
            <Button variant="text" icon="edit_note" onClick={quick.begin}>
              {t("activity_assignment.quick")}
            </Button>
          ) : null}
        </Stack>
        {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
        <ScrollRegion framed label={t("activity_assignment.submissions")} busy={reading}>
          <Table size="small" aria-label={t("activity_assignment.submissions")}>
            <TableHead>
              <TableRow>
                <TableCell>{sorted("name", t("activity_assignment.person"))}</TableCell>
                <TableCell>{t("activity_assignment.standing.column")}</TableCell>
                <TableCell sx={wide}>{sorted("handed_in", t("activity_assignment.date"))}</TableCell>
                <TableCell sx={wide}>{t("activity_assignment.contents")}</TableCell>
                {max ? <TableCell align="right">{t("activity_assignment.grade")}</TableCell> : null}
                {moves && !viewing ? <TableCell padding="checkbox" aria-label={t("activity_assignment.actions")} /> : null}
              </TableRow>
            </TableHead>
            <TableBody>
              {page.items.map((one) => {
                const standing = standingOf(one);
                return (
                  <TableRow key={one.key} hover>
                    <TableCell component="th" scope="row">
                      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
                        <MuiLink component={Link} href={submissionsHref(list, asked, one.key)} sx={{ fontWeight: 600, overflowWrap: "anywhere" }}>
                          {one.name}
                        </MuiLink>
                        {one.active ? null : <StatusBadge tone="neutral" label={t("activity_assignment.left.course")} />}
                      </Stack>
                    </TableCell>
                    <TableCell>
                      <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 0.5 }}>
                        <StatusBadge tone={STANDING_TONES[standing]} label={t(`activity_assignment.standing.${standing}`)} />
                        {one.late ? <StatusBadge tone="danger" label={t("activity_assignment.late")} /> : null}
                      </Stack>
                      <OwnDatesNote own={one.own_dates} />
                    </TableCell>
                    <TableCell sx={wide}>
                      <Typography variant="body2" color="text.secondary" suppressHydrationWarning>
                        {one.handed_in_at && one.state === "submitted" ? date(one.handed_in_at) : ""}
                      </Typography>
                    </TableCell>
                    <TableCell sx={wide}>
                      <Typography variant="body2" color="text.secondary">
                        {contents(one)}
                      </Typography>
                    </TableCell>
                    {max ? <TableCell align="right">{quick.open && one.account !== own ? quick.field(one) : one.grade ? t("activity_assignment.grade.of", { value: number(one.grade), max: number(max) }) : ""}</TableCell> : null}
                    {moves && !viewing ? (
                      <TableCell padding="checkbox">
                        <ItemMenu label={t("activity_assignment.actions.of", { name: one.name })} actions={others.actions(one)} />
                      </TableCell>
                    ) : null}
                  </TableRow>
                );
              })}
              {page.items.length === 0 ? (
                <TableRow>
                  <TableCell colSpan={6}>
                    <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                      {t(asked.show === "to_grade" && !asked.q ? "activity_assignment.none.to_grade" : counts.expected || counts.handed_in ? "activity_assignment.none.found" : "activity_assignment.none")}
                    </Typography>
                  </TableCell>
                </TableRow>
              ) : null}
            </TableBody>
          </Table>
        </ScrollRegion>
        {pager}
        {others.dialog}
        {max ? quick.bar : null}
        {max && grading ? <SheetDialog module={module} max={max} open={bringing} onClose={() => setBringing(false)} /> : null}
      </Stack>
    </Box>
  );
}
