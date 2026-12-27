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

/** The ways a report is sent by email that the person arranged: how often, to whom and when next, to change or to stop. */

import { useState } from "react";

import { Button, ConfirmDialog, Row, RowList, SectionCard } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useAction } from "../shell/useAction";
import type { ReportSchedule } from "./types";

/** How many of those who receive it are named in its line. */
const NAMED = 3;

/** The props of `ReportSchedules`. */
export interface ReportSchedulesProps {
  readonly scope: string;
  readonly schedules: readonly ReportSchedule[];
  /** What one is narrowed by, in words. */
  readonly told: (schedule: ReportSchedule) => readonly string[];
  readonly onChange: (schedule: ReportSchedule) => void;
}

/** `<ReportSchedules scope={scope} schedules={schedules} told={told} onChange={edit} />` */
export function ReportSchedules({ scope, schedules, told, onChange }: ReportSchedulesProps) {
  const { t, day } = useI18n();
  const { busy, run } = useAction({ refresh: true });
  const [stopping, setStopping] = useState<ReportSchedule | null>(null);
  if (!schedules.length) return null;
  const names = ({ people }: ReportSchedule) => {
    const named = people.slice(0, NAMED).map(({ name }) => name || t("messages.unnamed")).join(", ");
    return people.length > NAMED ? t("reports.schedule.people.more", { names: named, n: people.length - NAMED }) : t("reports.schedule.people", { names: named });
  };
  const stop = async () => {
    if (await run(() => browserApi(`/reports/scopes/${scope}/schedules/${stopping!.id}`, { method: "DELETE" }), { done: t("reports.schedule.stopped") })) setStopping(null);
  };
  return (
    <SectionCard icon="schedule_send" title={t("reports.schedules")} lead={t("reports.schedules.lead")}>
      <RowList label={t("reports.schedules")}>
        {schedules.map((one) => (
          <Row
            key={one.id}
            icon="schedule_send"
            title={[t(`reports.schedule.${one.every}`), ...told(one)].join(" · ")}
            meta={
              <span suppressHydrationWarning>
                {names(one)} · {t("reports.schedule.next", { date: day(one.next_at) })}
              </span>
            }
            actions={
              <>
                <Button variant="text" size="small" onClick={() => onChange(one)}>
                  {t("reports.schedule.change")}
                </Button>
                <Button variant="text" size="small" tone="danger" onClick={() => setStopping(one)}>
                  {t("reports.schedule.stop")}
                </Button>
              </>
            }
          />
        ))}
      </RowList>
      <ConfirmDialog open={stopping !== null} title={t("reports.schedule.stop.title")} confirmLabel={t("reports.schedule.stop")} cancelLabel={t("action.cancel")} tone="danger" busy={busy} onClose={() => setStopping(null)} onConfirm={() => void stop()}>
        {t("reports.schedule.stop.lead")}
      </ConfirmDialog>
    </SectionCard>
  );
}
