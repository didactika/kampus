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
 * A report sent by email: how often and to whom, among those who may read it. It keeps what the report was narrowed by
 * when it was arranged, but for its period, which is that of each time.
 */

import { useState } from "react";

import { SelectField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { FormDialog } from "../shell/FormDialog";
import { PeopleChooser } from "../shell/PeopleChooser";
import { useAction } from "../shell/useAction";
import { filterOf } from "./asked";
import type { Report, ReportEvery, ReportReader, ReportSchedule } from "./types";

/** The most people a report is sent to. */
const MOST = 50;

/** The props of `ScheduleDialog`. */
export interface ScheduleDialogProps {
  readonly open: boolean;
  /** The campus or the course the report is read in. */
  readonly scope: string;
  readonly report: Report;
  /** What it is narrowed by, for one that is arranged now. */
  readonly choices: Readonly<Record<string, string | number>>;
  /** The one that is changed; none for one that is arranged now. */
  readonly there: ReportSchedule | null;
  readonly onClose: () => void;
}

/** Whether a report that is sent tells only of the week or the month that ended: one with a period, but for those by months. */
const byPeriod = (report: Report) => Boolean(filterOf(report, "period")) && !report.columns.some(({ holds }) => holds === "month");

/** `<ScheduleDialog open={arranging} scope={scope} report={report} choices={choices} there={null} onClose={close} />` */
export function ScheduleDialog({ open, scope, report, choices, there, onClose }: ScheduleDialogProps) {
  const { t } = useI18n();
  const [every, setEvery] = useState<ReportEvery>("week");
  const [people, setPeople] = useState<readonly ReportReader[]>([]);
  const { busy, run } = useAction({
    refresh: true,
    words: { "reports.schedule_invalid": t("reports.schedule.invalid", { most: MOST }), "reports.too_many_schedules": t("reports.schedule.too_many") },
  });

  // Each time it opens it shows what is arranged, before anything can be chosen in it.
  const [was, setWas] = useState(false);
  if (open !== was) {
    setWas(open);
    if (open) {
      setEvery(there?.every ?? "week");
      setPeople(there?.people ?? []);
    }
  }

  const save = () =>
    run(
      async () => {
        const body = { choices: there?.choices ?? choices, every, people: people.map(({ account }) => account) };
        await (there ? browserApi(`/reports/scopes/${scope}/schedules/${there.id}`, { method: "PUT", body }) : browserApi(`/reports/scopes/${scope}/reports/${report.code}/schedules`, { method: "POST", body }));
        onClose();
      },
      { done: t(there ? "reports.schedule.changed" : "reports.schedule.done") },
    );
  const often = (one: ReportEvery) => ({ value: one, label: t(`reports.schedule.${one}${byPeriod(report) ? ".before" : ""}`) });
  return (
    <FormDialog open={open} title={t("reports.schedule")} lead={t("reports.schedule.lead")} submit={t(there ? "reports.schedule.save" : "reports.schedule.arrange")} icon={there ? "save" : "schedule_send"} busy={busy} ready={people.length > 0 && people.length <= MOST} onSubmit={() => void save()} onClose={onClose}>
      <SelectField label={t("reports.schedule.every")} width="full" value={every} onChange={(value) => setEvery(value as ReportEvery)} options={[often("week"), often("month")]} />
      <PeopleChooser
        chosen={people}
        onChoose={setPeople}
        find={(words) => `/reports/scopes/${scope}/reports/${report.code}/readers${words ? `?search=${encodeURIComponent(words)}` : ""}`}
        label={t("reports.schedule.find")}
        hint={t("reports.schedule.find.hint")}
        nobody={t("reports.schedule.nobody")}
        before={t("reports.schedule.nobody")}
        error={people.length > MOST ? t("reports.schedule.invalid", { most: MOST }) : undefined}
      />
    </FormDialog>
  );
}
