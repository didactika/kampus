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

/** How far the person has gone in a course, on its card: a bar with how many of its activities are done. */

import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { StatusBadge } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import type { CourseAdvance } from "./my-courses";

/** `<CourseProgress advance={advances[course.id]} />`: nothing for a course that asks for nothing. */
export function CourseProgress({ advance }: { readonly advance: CourseAdvance | undefined }) {
  const { t, number } = useI18n();
  if (!advance || (advance.total === 0 && !advance.completed)) return null;
  if (advance.completed) return <StatusBadge tone="success" label={t("mycourses.completed")} />;
  const percent = Math.floor((advance.done / advance.total) * 100);
  const told = t("course.progress.done", { done: advance.done, total: advance.total });
  return (
    <Stack spacing={0.5} sx={{ inlineSize: "100%" }}>
      <LinearProgress variant="determinate" value={percent} aria-label={t("course.progress")} aria-valuetext={told} sx={{ blockSize: 6 }} />
      <Stack direction="row" spacing={1} sx={{ justifyContent: "space-between", color: "text.secondary" }}>
        <Typography variant="caption">{told}</Typography>
        <Typography variant="caption" sx={{ flexShrink: 0, whiteSpace: "nowrap" }}>{t("grades.percent", { value: number(percent) })}</Typography>
      </Stack>
    </Stack>
  );
}
