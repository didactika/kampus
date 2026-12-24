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

/** The head of the page of a course: the way back, its cover, its code and category, its name, summary and facts. */

import Box from "@mui/material/Box";
import Button from "@mui/material/Button";
import Card from "@mui/material/Card";
import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { CoverArt, Icon, StatusBadge } from "@kampus/ui";

import type { CourseWithOwners } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { subjectIcon } from "../courses/subject";
import { courseHome } from "../view-as/place";
import { ViewAsButton } from "../view-as/ViewAsButton";

/** The props of `CourseHeader`. */
export interface CourseHeaderProps {
  readonly course: CourseWithOwners;
  readonly categoryPath: string | null;
  /** How many activities the course has, when the person may read them. */
  readonly activities?: number;
  /** Whether the person builds its content, and so is offered its editor. */
  readonly builds?: boolean;
  /** Whether the person reads its participants, and so is offered their page. */
  readonly enrols?: boolean;
  /** Whether the person reads its grader report, and so is offered the grades of the course. */
  readonly grades?: boolean;
  /** Whether the person follows the progress of everyone in it or sets what completes it, and so is offered its progress. */
  readonly progress?: boolean;
  /** Whether the person may see it as other roles do, and so is offered to. */
  readonly viewsAs?: boolean;
}

/** `<CourseHeader course={…} categoryPath="Science" activities={12} />` */
export function CourseHeader({ course, categoryPath, activities, builds = false, enrols = false, grades = false, progress = false, viewsAs = false }: CourseHeaderProps) {
  const { t, calendarDay, languageName } = useI18n();
  const dates =
    course.starts_at && course.ends_at ? t("course.dates", { from: calendarDay(course.starts_at), to: calendarDay(course.ends_at) }) : course.starts_at ? t("course.starts", { date: calendarDay(course.starts_at) }) : null;
  return (
    <>
      <Button component={Link} href="/courses" variant="text" startIcon={<Icon name="arrow_back" size="small" />} sx={{ mb: 2, ml: -1.5 }}>
        {t("nav.courses")}
      </Button>
      <Card sx={{ mb: 3, overflow: "hidden", border: 0, boxShadow: 2 }}>
        <CoverArt seed={course.id} icon={subjectIcon(course.full_name, course.short_name, categoryPath)} height={160}>
          {course.state !== "published" ? <StatusBadge tone={course.state === "draft" ? "warning" : "neutral"} label={t(`coursestate.${course.state}`)} /> : null}
        </CoverArt>
        <Box sx={{ p: { xs: 3, md: 4 } }}>
          <Typography variant="overline" color="text.secondary">
            {[course.code ?? course.short_name, categoryPath].filter(Boolean).join(" · ")}
          </Typography>
          <Typography variant="h1" sx={{ mt: 0.5 }}>
            {course.full_name}
          </Typography>
          {course.summary ? (
            <Typography color="text.secondary" sx={{ mt: 1.5, maxInlineSize: "75ch" }}>
              {course.summary}
            </Typography>
          ) : null}
          <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, mt: 2 }}>
            {dates ? <Chip icon={<Icon name="event" size="small" />} label={dates} variant="outlined" /> : null}
            {course.language_code ? <Chip icon={<Icon name="translate" size="small" />} label={languageName(course.language_code)} variant="outlined" /> : null}
            {activities === undefined ? null : <Chip icon={<Icon name="menu_book" size="small" />} label={t("course.section.count", { n: activities })} variant="outlined" />}
          </Stack>
          {builds || enrols || grades || progress || viewsAs ? (
            <Stack direction="row" useFlexGap spacing={1} sx={{ mt: 2.5, flexWrap: "wrap" }}>
              {builds ? (
                <Button component={Link} href={`/courses/${course.id}/content`} variant="contained" startIcon={<Icon name="edit_note" size="small" />}>
                  {t("builder.open")}
                </Button>
              ) : null}
              {enrols ? (
                <Button component={Link} href={`/courses/${course.id}/participants`} variant="outlined" startIcon={<Icon name="groups" size="small" />}>
                  {t("participants.open")}
                </Button>
              ) : null}
              {grades ? (
                <Button component={Link} href={`/courses/${course.id}/grades`} variant="outlined" startIcon={<Icon name="grading" size="small" />}>
                  {t("grades.open")}
                </Button>
              ) : null}
              {progress ? (
                <Button component={Link} href={`/courses/${course.id}/progress`} variant="outlined" startIcon={<Icon name="trending_up" size="small" />}>
                  {t("tracking.open.page")}
                </Button>
              ) : null}
              {viewsAs ? <ViewAsButton place={{ scope: course.scope, name: course.full_name, home: courseHome(course.id) }} /> : null}
            </Stack>
          ) : null}
        </Box>
      </Card>
    </>
  );
}
