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

/** The cover of a course on its first page: its picture, its code, its summary and its facts. Its name is in the head above. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import Chip from "@mui/material/Chip";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { CoverArt, Icon } from "@kampus/ui";

import type { CourseWithOwners } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { subjectIcon } from "../courses/subject";

/** The props of `CourseCover`. */
export interface CourseCoverProps {
  readonly course: CourseWithOwners;
  readonly category: string | null;
  /** How many activities the course has, when the person may read them. */
  readonly activities?: number;
}

/** `<CourseCover course={course} category="Science" activities={12} />` */
export function CourseCover({ course, category, activities }: CourseCoverProps) {
  const { t, calendarDay, languageName } = useI18n();
  const dates =
    course.starts_at && course.ends_at ? t("course.dates", { from: calendarDay(course.starts_at), to: calendarDay(course.ends_at) }) : course.starts_at ? t("course.starts", { date: calendarDay(course.starts_at) }) : null;
  const facts = [
    ...(course.code ? [{ icon: null, label: course.code }] : []),
    ...(dates ? [{ icon: "event", label: dates }] : []),
    ...(course.language_code ? [{ icon: "translate", label: languageName(course.language_code) }] : []),
    ...(activities === undefined ? [] : [{ icon: "menu_book", label: t("course.section.count", { n: activities }) }]),
  ];
  return (
    <Card sx={{ mb: 3, overflow: "hidden", border: 0, boxShadow: 2 }}>
      <CoverArt seed={course.id} icon={subjectIcon(course.full_name, course.short_name, category)} height={140} />
      {course.summary || facts.length ? (
        <Box sx={{ px: { xs: 2.5, md: 3 }, py: 2.5 }}>
          {course.summary ? (
            <Typography color="text.secondary" sx={{ maxInlineSize: "75ch" }}>
              {course.summary}
            </Typography>
          ) : null}
          {facts.length ? (
            <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, mt: course.summary ? 2 : 0 }}>
              {facts.map((fact) => (
                <Chip key={fact.icon ?? "code"} {...(fact.icon ? { icon: <Icon name={fact.icon} size="small" /> } : {})} label={fact.label} variant="outlined" />
              ))}
            </Stack>
          ) : null}
        </Box>
      ) : null}
    </Card>
  );
}
