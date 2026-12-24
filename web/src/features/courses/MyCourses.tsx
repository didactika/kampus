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
 * The courses a person takes part in: those that go on now, that come and that ended, the ones they starred and the
 * ones they put away, searched, in the order they choose, as cards or as a list, each with how far they have gone. The
 * server searches, orders and counts; what the person asks stays in the address of the page.
 */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import Chip from "@mui/material/Chip";
import IconButton from "@mui/material/IconButton";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import { useState } from "react";

import { Button, Icon, ListToolbar, PillSelect, ViewToggle } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useAddress } from "../lists/useAddress";
import { usePagedRead, type Served } from "../lists/usePagedRead";
import { EmptyState } from "../shell/EmptyState";
import { Failure } from "../shell/Failure";
import { useAction } from "../shell/useAction";
import { CourseCard, CourseRow } from "./CourseCard";
import { CourseProgress } from "./CourseProgress";
import { MY_SORTS, MY_VIEWS, myCoursesAddress, readMyCourses, USUALLY, viewOf, type CourseMark, type MyCourse, type OwnCourses } from "./my-courses";

/** What a card of one's own course shows: where it is and when it goes on, as the catalogue tells it. */
const CARD = [
  { code: "starts", label: "" },
  { code: "ends", label: "" },
] as const;

/** Reads a page with the session of the person. */
const load = (address: string) => readMyCourses(address, browserApi);

/** The marks a person puts on a course of theirs. */
function Marks({ item, onMark }: { readonly item: MyCourse; readonly onMark: (mark: CourseMark) => void }) {
  const { t } = useI18n();
  const { starred, put_away } = item.mark;
  const name = item.course.full_name;
  const look = { bgcolor: "background.paper", boxShadow: 1, "&:hover": { bgcolor: "surface.containerHigh" } };
  return (
    <>
      <Tooltip title={t(starred ? "mycourses.unstar" : "mycourses.star")}>
        <IconButton size="small" aria-label={t("mycourses.star.of", { name })} aria-pressed={starred} onClick={() => onMark({ ...item.mark, starred: !starred })} sx={{ ...look, color: starred ? "warning.main" : "text.secondary" }}>
          <Icon name={starred ? "star_fill" : "star"} size="small" />
        </IconButton>
      </Tooltip>
      <Tooltip title={t(put_away ? "mycourses.bringback" : "mycourses.putaway")}>
        <IconButton size="small" aria-label={t("mycourses.putaway.of", { name })} aria-pressed={put_away} onClick={() => onMark({ ...item.mark, put_away: !put_away })} sx={{ ...look, color: "text.secondary" }}>
          <Icon name={put_away ? "visibility" : "visibility_off"} size="small" />
        </IconButton>
      </Tooltip>
    </>
  );
}

/** The props of `MyCourses`. */
export interface MyCoursesProps {
  /** The campus whose courses they are. */
  readonly campus: string;
  /** The page of them the server read with the page of the client. */
  readonly first: Served<OwnCourses>;
}

/** `<MyCourses campus={campus} first={{ address, page }} />` */
export function MyCourses({ campus, first }: MyCoursesProps) {
  const { t, language } = useI18n();
  const [asked, ask] = useAddress(USUALLY);
  const { page, reading, failure, again, pager } = usePagedRead(myCoursesAddress(campus, asked, language), first, load);
  const { run } = useAction({ refresh: true });
  /** The marks just put, shown until the list is read again. */
  const [marks, setMarks] = useState<Readonly<Record<string, CourseMark>>>({});
  const view = viewOf(asked.view);
  const items = page.items.map((item) => ({ ...item, mark: marks[item.course.id] ?? item.mark }));
  const none = page.counts.all === 0 && page.counts.put_away === 0 && !asked.q;

  const put = (item: MyCourse, mark: CourseMark) => {
    const { id, full_name: name } = item.course;
    setMarks((now) => ({ ...now, [id]: mark }));
    void run(
      async () => {
        try {
          await browserApi(`/courses/courses/${id}/my-mark`, { method: "PUT", body: mark });
        } catch (failure) {
          setMarks((now) => ({ ...now, [id]: item.mark }));
          throw failure;
        }
      },
      mark.put_away === item.mark.put_away ? {} : { done: t(mark.put_away ? "mycourses.putaway.done" : "mycourses.bringback.done", { name }) },
    );
  };
  const shown = (item: MyCourse) => ({ course: item.course, card: CARD, progress: <CourseProgress advance={page.advances[item.course.id]} />, actions: <Marks item={item} onMark={(mark) => put(item, mark)} /> });

  if (none) {
    return (
      <Card>
        <EmptyState
          icon="school"
          message={t("mycourses.none")}
          action={
            <Button variant="tonal" icon="menu_book" href="/courses">
              {t("mycourses.catalogue")}
            </Button>
          }
        />
      </Card>
    );
  }
  return (
    <Box aria-busy={reading}>
      <Stack direction="row" useFlexGap role="group" aria-label={t("mycourses.views")} sx={{ flexWrap: "wrap", gap: 1, mb: 2 }}>
        {MY_VIEWS.map((one) => (
          <Chip key={one} label={t("mycourses.view.count", { name: t(`mycourses.view.${one}`), n: page.counts[one] })} color={one === view ? "primary" : "default"} variant={one === view ? "filled" : "outlined"} aria-pressed={one === view} onClick={() => ask({ view: one })} />
        ))}
      </Stack>
      <ListToolbar
        search={asked.q}
        onSearch={(q) => q !== asked.q && ask({ q })}
        searchLabel={t("mycourses.search")}
        filtersLabel={t("catalogue.filters")}
        resetLabel={t("catalogue.reset")}
        view={
          <>
            <PillSelect label={t("catalogue.sort")} icon="sort" value={asked.sort} onChange={(sort) => ask({ sort })} options={MY_SORTS.map((sort) => ({ value: sort, label: t(`mycourses.sort.${sort}`) }))} />
            <ViewToggle
              label={t("catalogue.view")}
              value={asked.as}
              onChange={(as) => ask({ as })}
              options={[
                { value: "grid", label: t("view.grid"), icon: "grid_view" },
                { value: "list", label: t("view.list"), icon: "view_list" },
              ]}
            />
          </>
        }
      />
      <Box sx={{ blockSize: 4, mb: 1 }}>{reading ? <LinearProgress aria-label={t("mycourses.reading")} /> : null}</Box>
      {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
      {items.length === 0 ? (
        <Card>
          <EmptyState icon="search" message={t(asked.q ? "catalogue.nomatch" : `mycourses.empty.${view}`)} />
        </Card>
      ) : asked.as === "list" ? (
        <Card sx={{ p: 1 }}>
          <Stack divider={<Box sx={{ borderBottom: 1, borderColor: "divider", mx: 1.5 }} />}>
            {items.map((item) => (
              <CourseRow key={item.course.id} {...shown(item)} />
            ))}
          </Stack>
        </Card>
      ) : (
        <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: "repeat(auto-fill, minmax(min(100%, 280px), 1fr))" }}>
          {items.map((item) => (
            <CourseCard key={item.course.id} {...shown(item)} />
          ))}
        </Box>
      )}
      {pager}
    </Box>
  );
}
