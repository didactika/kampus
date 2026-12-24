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

/**
 * The courses of a category, a page at a time: the ones chosen on the page shown are published, archived or moved
 * together, and one dragged onto a category of the tree moves there.
 */

import Checkbox from "@mui/material/Checkbox";
import Stack from "@mui/material/Stack";
import Table from "@mui/material/Table";
import TableBody from "@mui/material/TableBody";
import TableCell from "@mui/material/TableCell";
import TableHead from "@mui/material/TableHead";
import TableRow from "@mui/material/TableRow";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button, ScrollRegion, SelectionBar, StatusBadge, useToast } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import { each } from "../../../api/each";
import type { Category, CoursePage } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { type Served, usePagedRead } from "../../lists/usePagedRead";
import { Failure } from "../../shell/Failure";
import { useAction } from "../../shell/useAction";
import { coursesAddress } from "./courses-address";
import { drag } from "./dragging";
import { MoveDialog, type Moving } from "./MoveDialog";
import { nextStates, stateTone } from "./words";

/** The props of `CategoryCourses`. */
export interface CategoryCoursesProps {
  readonly campus: string;
  readonly category: Category;
  /** The first page of its courses, and where the server read it. */
  readonly first: Served<CoursePage>;
}

/** `<CategoryCourses campus={campus} category={category} first={{ address, page }} />` */
export function CategoryCourses({ campus, category, first }: CategoryCoursesProps) {
  const { t, calendarDay } = useI18n();
  const router = useRouter();
  const toast = useToast();
  const { busy, run } = useAction({ refresh: true });
  const { page, reading, failure, again, pager } = usePagedRead(coursesAddress(category.id), first);
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [moving, setMoving] = useState<Moving | null>(null);
  const list = page.items;
  // Only the courses of the page shown count as chosen: those of another one are never changed out of sight.
  const here = list.filter((c) => picked.has(c.id));
  const all = list.length > 0 && here.length === list.length;

  /** Publishes or archives the courses chosen that may go there; the others are left as they are. */
  const changeState = (to: "published" | "archived") =>
    run(async () => {
      const able = here.filter((c) => nextStates(c.state).includes(to));
      const failed = await each(able, (course) => browserApi(`/courses/courses/${course.id}/state`, { method: "PUT", headers: versioned(course.version), body: { to } }));
      const skipped = here.length - able.length;
      setPicked(new Set(failed.map(({ item }) => item.id)));
      toast(failed.length ? t("admin.courses.bulk.partial", { n: failed.length }) : skipped ? t("admin.courses.bulk.skipped", { n: able.length, skipped }) : t(`admin.courses.state.done.${to}`), failed.length ? "danger" : "success");
    });

  return (
    <Stack spacing={1.5}>
      <Stack direction="row" spacing={1} sx={{ alignItems: "baseline", flexWrap: "wrap" }}>
        <Typography variant="h3" component="h2">
          {category.name}
        </Typography>
        {category.code ? (
          <Typography variant="body2" color="text.secondary">
            {category.code}
          </Typography>
        ) : null}
        {category.visibility.mode === "hidden" ? <StatusBadge label={t("admin.courses.hidden")} tone="neutral" /> : null}
      </Stack>
      <SelectionBar count={here.length} label={t("admin.courses.bulk")} message={t("admin.courses.chosen", { n: here.length })} clearLabel={t("admin.people.unchoose")} onClear={() => setPicked(new Set())}>
        <Button variant="tonal" icon="publish" busy={busy} onClick={() => void changeState("published")}>
          {t("admin.courses.state.to.published")}
        </Button>
        <Button variant="tonal" icon="inventory_2" busy={busy} onClick={() => void changeState("archived")}>
          {t("admin.courses.state.to.archived")}
        </Button>
        <Button variant="tonal" icon="drive_file_move" busy={busy} onClick={() => setMoving({ kind: "course", items: here })}>
          {t("admin.courses.move")}
        </Button>
      </SelectionBar>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      <ScrollRegion framed label={t("admin.courses.of", { name: category.name })}>
        <Table size="small" aria-label={t("admin.courses.of", { name: category.name })} aria-busy={reading}>
          <TableHead>
            <TableRow>
              <TableCell padding="checkbox">
                <Checkbox
                  checked={all}
                  indeterminate={here.length > 0 && !all}
                  disabled={!list.length}
                  onChange={() => setPicked(all ? new Set() : new Set(list.map((c) => c.id)))}
                  slotProps={{ input: { "aria-label": t("admin.courses.choose.all") } }}
                />
              </TableCell>
              <TableCell>{t("admin.courses.course")}</TableCell>
              <TableCell>{t("admin.courses.state")}</TableCell>
              <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>{t("admin.courses.dates")}</TableCell>
            </TableRow>
          </TableHead>
          <TableBody>
            {list.map((course) => (
              <TableRow
                key={course.id}
                hover
                selected={picked.has(course.id)}
                draggable
                onDragStart={(event) => drag(event.dataTransfer, "course", course)}
              >
                <TableCell padding="checkbox">
                  <Checkbox
                    checked={picked.has(course.id)}
                    onChange={() =>
                      setPicked((now) => {
                        const next = new Set(now);
                        if (next.has(course.id)) next.delete(course.id);
                        else next.add(course.id);
                        return next;
                      })
                    }
                    slotProps={{ input: { "aria-label": t("admin.courses.choose.one", { name: course.full_name }) } }}
                  />
                </TableCell>
                <TableCell>
                  <Typography component={Link} href={`/courses/${course.id}/settings`} variant="body2" sx={{ fontWeight: 600, color: "text.primary", textDecoration: "none", "&:hover": { textDecoration: "underline" } }}>
                    {course.full_name}
                  </Typography>
                  <Typography variant="caption" color="text.secondary" component="div">
                    {[course.short_name, course.code].filter(Boolean).join(" · ")}
                  </Typography>
                </TableCell>
                <TableCell>
                  <StatusBadge label={t(`admin.courses.state.${course.state}`)} tone={stateTone(course.state)} />
                </TableCell>
                <TableCell sx={{ display: { xs: "none", md: "table-cell" } }}>
                  <Typography variant="body2" color="text.secondary">
                    {course.starts_at ? `${calendarDay(course.starts_at)}${course.ends_at ? ` – ${calendarDay(course.ends_at)}` : ""}` : t("admin.courses.nodates")}
                  </Typography>
                </TableCell>
              </TableRow>
            ))}
            {list.length === 0 ? (
              <TableRow>
                <TableCell colSpan={4}>
                  <Typography color="text.secondary" sx={{ py: 3, textAlign: "center" }}>
                    {t("admin.courses.none")}
                  </Typography>
                </TableCell>
              </TableRow>
            ) : null}
          </TableBody>
        </Table>
      </ScrollRegion>
      {pager}
      <MoveDialog
        campus={campus}
        subject={moving}
        onClose={() => setMoving(null)}
        onDone={() => {
          setMoving(null);
          setPicked(new Set());
          router.refresh();
        }}
      />
    </Stack>
  );
}
