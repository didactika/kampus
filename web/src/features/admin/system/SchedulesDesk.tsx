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
 * What the installation does by itself every so often: when each task is done, when it was done last and when it will be
 * again. How often it is done is changed in the words of people, it may be stopped, and it may be done at once.
 */

import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button, Row, RowList, SectionCard, StatusBadge } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import type { JobType, Schedule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { textOr } from "../../../i18n/translator";
import { EmptyState } from "../../shell/EmptyState";
import { useAction } from "../../shell/useAction";
import { repeatsOf, weekdayName } from "./cadence";
import { ScheduleDialog } from "./ScheduleDialog";
import { jobName, moduleOf } from "./words";

/** The props of `SchedulesDesk`. */
export interface SchedulesDeskProps {
  readonly schedules: readonly Schedule[];
  readonly types: readonly JobType[];
}

/** `<SchedulesDesk schedules={schedules} types={types} />` */
export function SchedulesDesk({ schedules, types }: SchedulesDeskProps) {
  const { t, language, timeZone, date, relative } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const [changing, setChanging] = useState<Schedule | null>(null);
  const [running, setRunning] = useState<string | null>(null);
  const summaries = new Map(types.map((type) => [type.code, type.summary]));
  const name = (schedule: Schedule) => jobName(t, schedule.type_code, summaries.get(schedule.type_code));
  const module = (schedule: Schedule) => textOr(t, `${moduleOf(schedule.type_code)}.name`, moduleOf(schedule.type_code));
  const order = new Intl.Collator(language).compare;
  const sorted = [...schedules].sort((a, b) => order(module(a), module(b)) || order(name(a), name(b)));

  /** How often a task is done, in words. */
  const often = (schedule: Schedule): string => {
    const { cadence, every, minute, time, weekday, rule } = repeatsOf(schedule.cron);
    if (cadence === "minutes") return t("admin.schedules.often.minutes", { n: Number(every) });
    if (cadence === "hourly") return t("admin.schedules.often.hourly", { minute: minute.padStart(2, "0") });
    if (cadence === "daily") return t("admin.schedules.often.daily", { time });
    if (cadence === "weekly") return t("admin.schedules.often.weekly", { day: weekdayName(language, weekday), time });
    return t("admin.schedules.often.custom", { rule });
  };
  /** Whether the hour of a task is told by another clock than that of the reader, who sees by theirs when it is done next. */
  const elsewhere = (schedule: Schedule) => schedule.time_zone !== timeZone && !["minutes", "hourly"].includes(repeatsOf(schedule.cron).cadence);
  const now = (schedule: Schedule) => {
    setRunning(schedule.id);
    void run(() => browserApi(`/tasks/schedules/${schedule.id}/run`, { method: "POST" }), { done: t("admin.schedules.running") }).then(() => setRunning(null));
  };

  return (
    <SectionCard icon="event_repeat" title={t("admin.schedules.title")} lead={t("admin.schedules.lead")}>
      {sorted.length ? (
        <RowList label={t("admin.schedules.title")}>
          {sorted.map((schedule) => (
            <Row
              key={schedule.id}
              title={name(schedule)}
              meta={
                <Stack spacing={0.5}>
                  <Stack direction="row" spacing={1} useFlexGap sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                    <span>{module(schedule)}</span>
                    <span>{often(schedule)}</span>
                    {elsewhere(schedule) ? <span>{t("admin.schedules.zone.of", { zone: schedule.time_zone.replaceAll("_", " ") })}</span> : null}
                    {schedule.enabled ? null : <StatusBadge label={t("admin.schedules.stopped")} tone="warning" />}
                  </Stack>
                  <span suppressHydrationWarning>
                    {schedule.last_run_at ? t("admin.schedules.last", { when: relative(schedule.last_run_at) }) : t("admin.schedules.never")}
                    {schedule.enabled ? ` · ${t("admin.schedules.next", { date: date(schedule.next_run_at) })}` : null}
                  </span>
                </Stack>
              }
              actions={
                <Stack direction="row" spacing={1} useFlexGap sx={{ flexWrap: "wrap" }}>
                  <Button variant="outlined" size="small" busy={busy && running === schedule.id} aria-label={t("admin.schedules.run.of", { name: name(schedule) })} onClick={() => now(schedule)}>
                    {t("admin.schedules.run")}
                  </Button>
                  <Button variant="text" size="small" aria-label={t("admin.schedules.change.of", { name: name(schedule) })} onClick={() => setChanging(schedule)}>
                    {t("admin.schedules.change")}
                  </Button>
                </Stack>
              }
            />
          ))}
        </RowList>
      ) : (
        <EmptyState icon="event_repeat" message={t("admin.schedules.none")} />
      )}
      {changing ? <ScheduleDialog key={`${changing.id}/${changing.version}`} schedule={changing} name={name(changing)} onClose={() => setChanging(null)} /> : null}
    </SectionCard>
  );
}
