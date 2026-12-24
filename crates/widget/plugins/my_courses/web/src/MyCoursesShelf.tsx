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

/** The first courses of a person as cards, each with how far they have gone, and a way to all of them. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import Stack from "@mui/material/Stack";
import { useId } from "react";

import { Button } from "@kampus/ui";

import type { OwnCourses } from "@kampus/web/host";
import { CourseCard, CourseProgress, EditableText, EmptyState, useI18n } from "@kampus/web/host/client";

/** What each card shows besides the name and the progress. */
const CARD = [{ code: "ends", label: "" }] as const;

/** The props of `MyCoursesShelf`. */
export interface MyCoursesShelfProps {
  readonly courses: OwnCourses;
  /** Its heading: a text, or one per language; the name of the widget when none is given. */
  readonly heading?: unknown;
  /** The view of the courses it shows, for the way to all of them. */
  readonly view: string;
}

/** `<MyCoursesShelf courses={courses} view="in_progress" />` */
export function MyCoursesShelf({ courses, heading, view }: MyCoursesShelfProps) {
  const { t } = useI18n();
  const title = useId();
  const none = courses.counts.all === 0;
  return (
    <Box component="section" aria-labelledby={title} sx={{ display: "flex", flexDirection: "column", minBlockSize: 0 }}>
      <Stack direction="row" spacing={2} sx={{ flex: "none", alignItems: "center", justifyContent: "space-between", mb: 1.5 }}>
        <EditableText id={title} setting="heading" value={heading} fallback={t("widget_my_courses.name")} variant="h2" component="h2" />
        <Button variant="text" icon="arrow_forward" href={view === "all" || courses.items.length === 0 ? "/my-courses" : `/my-courses?view=${view}`}>
          {t("mycourses.all")}
        </Button>
      </Stack>
      {courses.items.length === 0 ? (
        <Card>
          <EmptyState
            icon="school"
            message={t(none ? "mycourses.none" : `mycourses.empty.${view}`)}
            action={
              <Button variant="tonal" icon="menu_book" href="/courses">
                {t("mycourses.catalogue")}
              </Button>
            }
          />
        </Card>
      ) : (
        // The heading stays; the courses scroll when the widget is shorter than they are.
        <Box sx={{ minBlockSize: 0, overflowY: "auto", p: 0.75, mx: -0.75 }}>
          <Box sx={{ display: "grid", gap: 2.5, gridTemplateColumns: "repeat(auto-fill, minmax(min(100%, 260px), 1fr))" }}>
            {courses.items.map(({ course }) => (
              <CourseCard key={course.id} course={course} card={CARD} progress={<CourseProgress advance={courses.advances[course.id]} />} />
            ))}
          </Box>
        </Box>
      )}
    </Box>
  );
}
