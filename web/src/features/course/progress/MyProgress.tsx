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

/** The progress of the person in a course: how far they have gone, whether they completed it, and each activity that counts. */

import Box from "@mui/material/Box";
import MuiLink from "@mui/material/Link";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { ProgressRing, Row, RowList, SectionCard, StatusBadge } from "@kampus/ui";

import type { ActivityState, CourseModule } from "../../../api/types";
import { activityHref } from "../../../host/activity";
import { useI18n } from "../../../i18n/I18nProvider";
import { EmptyState } from "../../shell/EmptyState";
import { PageHeader } from "../../shell/PageHeader";
import { advanceOf } from "../advance";
import { STATE_TONES } from "../activity-look";
import type { Mark } from "../course-data";
import { MarkDone } from "../MarkDone";
import type { CriterionState } from "./types";

/** Where the person stands in the course. */
export interface OwnStanding {
  readonly state: "in_progress" | "completed" | "not_tracked";
  readonly completed_at: string | null;
  readonly criteria: readonly CriterionState[];
}

/** The props of `MyProgress`. */
export interface MyProgressProps {
  readonly course: string;
  readonly standing: OwnStanding | null;
  /** The sections with the activities that count towards progress. */
  readonly sections: readonly { readonly id: string; readonly title: string | null; readonly modules: readonly CourseModule[] }[];
  readonly states: readonly ActivityState[];
  readonly marks: readonly Mark[];
  /** The icon of each type of activity, by its code. */
  readonly icons: Readonly<Record<string, string>>;
}

/** `<MyProgress course={id} standing={standing} sections={sections} states={states} marks={marks} icons={icons} />` */
export function MyProgress({ course, standing, sections, states, marks, icons }: MyProgressProps) {
  const { t, calendarDay } = useI18n();
  const modules = sections.flatMap((section) => section.modules);
  const { done, total } = advanceOf(modules, states, modules.map((module) => module.id));
  const stateOf = new Map(states.map((state) => [state.course_module, state.state as string]));
  const met = standing?.criteria.filter((criterion) => criterion.met).length ?? 0;
  if (!total && !standing?.criteria.length) {
    return (
      <Stack spacing={2.5}>
        <PageHeader title={t("progress.mine")} />
        <EmptyState icon="trending_up" message={t("course.empty.progress")} />
      </Stack>
    );
  }
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("progress.mine")} />
      <SectionCard title={t("course.progress.label")}>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={3} sx={{ alignItems: "center" }}>
          {total ? <ProgressRing value={(done / total) * 100} label={t("course.progress.label")} size={112} /> : null}
          <Stack spacing={1} sx={{ alignItems: { xs: "center", sm: "flex-start" } }}>
            {total ? <Typography>{t("course.progress.done", { done, total })}</Typography> : null}
            {standing?.criteria.length ? <Typography color="text.secondary">{t("progress.mine.met", { met, n: standing.criteria.length })}</Typography> : null}
            {standing?.state === "completed" ? <StatusBadge tone="success" label={standing.completed_at ? t("progress.mine.completed.on", { date: calendarDay(standing.completed_at) }) : t("progress.mine.completed")} /> : null}
          </Stack>
        </Stack>
      </SectionCard>
      {sections.map((section, at) =>
        section.modules.length ? (
          <SectionCard key={section.id} title={section.title ?? t("course.untitled", { n: at + 1 })}>
            <RowList label={section.title ?? t("course.untitled", { n: at + 1 })}>
              {section.modules.map((module) => {
                const state = stateOf.get(module.id) ?? "not_started";
                const mark = marks.find((one) => one.course_module === module.id);
                return (
                  <Row
                    key={module.id}
                    icon={icons[module.type] ?? "auto_stories"}
                    title={
                      <MuiLink component={Link} href={activityHref(course, module.id)} color="inherit" underline="hover">
                        {module.title}
                      </MuiLink>
                    }
                    actions={
                      <Box sx={{ display: "flex", flexWrap: "wrap", alignItems: "center", gap: 1 }}>
                        <StatusBadge tone={STATE_TONES[state] ?? "neutral"} label={t(`state.${state}`)} />
                        {mark && module.available ? <MarkDone module={module.id} title={module.title} marked={mark.marked} /> : null}
                      </Box>
                    }
                  />
                );
              })}
            </RowList>
          </SectionCard>
        ) : null,
      )}
    </Stack>
  );
}
