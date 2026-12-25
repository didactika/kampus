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
 * The page of a report, the same for every one: what it may be narrowed by, kept in its address so a view of it can be
 * shared, its rows, and the files it was taken to. It is drawn from what the report declares of itself, so one a module
 * adds needs nothing here.
 */

import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useMemo, useState } from "react";

import { Button, ListToolbar, PillSelect, SelectField, TextField } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { useAddress } from "../lists/useAddress";
import { EmptyState } from "../shell/EmptyState";
import { PageHeader, type PageHeaderProps } from "../shell/PageHeader";
import { useAction } from "../shell/useAction";
import { type Choice, choicesOf, daysOf, filterOf, reportAddress, takenOf, usualOf, waits } from "./asked";
import type { ReportData } from "./report-data";
import { ReportFiles } from "./ReportFiles";
import { ReportSchedules } from "./ReportSchedules";
import { ReportTable } from "./ReportTable";
import { ScheduleDialog } from "./ScheduleDialog";
import type { ReportSchedule } from "./types";
import { WriteDialog } from "./WriteDialog";

/** The props of `ReportView`. */
export interface ReportViewProps extends ReportData, Pick<PageHeaderProps, "back"> {
  /** The campus or the course it is read in. */
  readonly scope: string;
  /** The course, when it is of one. */
  readonly course?: string;
  /** Whether the reader opens the accounts of the campus. */
  readonly accounts: boolean;
}

/** `<ReportView scope={campus} accounts {...data} />` */
export function ReportView({ scope, course, accounts, back, report, exports, writes, served, files, schedules, groups, activities }: ReportViewProps) {
  const { t } = useI18n();
  const usual = useMemo(() => usualOf(report), [report]);
  const [asked, ask] = useAddress<Choice>(usual);
  const { busy, run } = useAction({ refresh: true, words: { "reports.exports_waiting": t("reports.export.waiting") } });
  const [writing, setWriting] = useState<{ readonly people: number | null } | null>(null);
  const [arranging, setArranging] = useState<{ readonly there: ReportSchedule | null } | null>(null);
  const waiting = waits(report, asked);
  const activity = filterOf(report, "activity");
  const days = filterOf(report, "days");
  const show = filterOf(report, "show");
  const period = [asked.from, asked.to].filter(Boolean).length;
  const narrowed = Object.keys(takenOf(report, asked)).some((choice) => choice !== "days" && !(choice === "activity" && activity?.required));

  const toFile = () => run(() => browserApi(`/reports/scopes/${scope}/reports/${report.code}/exports`, { method: "POST", body: choicesOf(report, asked) }), { done: t("reports.export.asked") });

  const dates = filterOf(report, "period") ? (
    <>
      <TextField label={t("reports.from")} type="date" width="short" value={asked.from} onChange={(event) => ask({ from: event.target.value })} />
      <TextField label={t("reports.to")} type="date" width="short" value={asked.to} onChange={(event) => ask({ to: event.target.value })} />
    </>
  ) : undefined;
  const view = (
    <>
      {days ? <PillSelect label={t("reports.days")} icon="event" value={asked.days} onChange={(value) => ask({ days: value })} options={daysOf(days, asked.days).map((n) => ({ value: String(n), label: t("reports.days.of", { n }) }))} /> : null}
      {show ? <PillSelect label={t("reports.show")} icon="filter_list" value={asked.show} onChange={(value) => ask({ show: value })} options={[{ value: "", label: t("reports.show.all") }, ...show.values.map((value) => ({ value, label: t(`${report.text}.show.${value}`) }))]} /> : null}
      {filterOf(report, "group") && groups.length ? <PillSelect label={t("reports.group")} icon="groups" value={asked.group} onChange={(value) => ask({ group: value })} options={[{ value: "", label: t("reports.group.all") }, ...groups.map(({ id, name }) => ({ value: id, label: name }))]} /> : null}
    </>
  );
  const actions = exports ? (
    <>
      <Button variant="outlined" icon="schedule_send" disabled={waiting} onClick={() => setArranging({ there: null })}>
        {t("reports.schedule")}
      </Button>
      <Button variant="outlined" icon="download" busy={busy} disabled={waiting} onClick={() => void toFile()}>
        {t("reports.export")}
      </Button>
    </>
  ) : null;

  /** What a report that is sent is narrowed by, in words. */
  const told = ({ choices }: ReportSchedule) =>
    [
      activities.find(({ id }) => id === choices.activity)?.title,
      groups.find(({ id }) => id === choices.group)?.name,
      choices.days ? t("reports.days.of", { n: choices.days }) : null,
      choices.show ? t(`${report.text}.show.${choices.show}`) : null,
      choices.search ? `"${choices.search}"` : null,
    ].filter((words): words is string => Boolean(words));

  /** How many people it lists, with the way to write to them. */
  const rows = (many: number | null) =>
    report.writes_to ? (
      <Stack direction="row" spacing={1.5} useFlexGap sx={{ alignItems: "center", justifyContent: "space-between", flexWrap: "wrap" }}>
        <Typography variant="body2" color="text.secondary">
          {many === null ? null : t("reports.people", { n: many })}
        </Typography>
        {writes ? (
          <Button variant="tonal" size="small" icon="mail" onClick={() => setWriting({ people: many })}>
            {t("reports.write")}
          </Button>
        ) : null}
      </Stack>
    ) : null;

  return (
    <Stack spacing={2.5}>
      <PageHeader title={t(report.text)} lead={t(`${report.text}.about`)} {...(back ? { back } : {})} actions={actions} />
      {activity ? (
        <SelectField
          label={t("reports.activity")}
          width="long"
          value={asked.activity}
          onChange={(value) => ask({ activity: value })}
          options={[{ value: "", label: t(activity.required ? "reports.activity.choose" : "reports.activity.all") }, ...activities.map(({ id, title, section }) => ({ value: id, label: title, group: section }))]}
        />
      ) : null}
      {waiting ? (
        <EmptyState icon={report.icon} message={t("reports.activity.first")} />
      ) : (
        <div>
          {filterOf(report, "search") ? (
            <ListToolbar
              search={asked.search}
              onSearch={(search) => ask({ search })}
              searchLabel={t("reports.search")}
              filters={dates}
              activeFilters={period}
              filtersLabel={t("catalogue.filters")}
              resetLabel={t("catalogue.reset")}
              onReset={() => ask({ from: "", to: "" })}
              view={view}
            />
          ) : (
            <Stack direction={{ xs: "column", sm: "row" }} spacing={2} useFlexGap sx={{ flexWrap: "wrap", alignItems: { sm: "flex-end" }, mb: 3, "&:empty": { display: "none" } }}>
              {dates}
              {view}
            </Stack>
          )}
          <ReportTable report={report} address={reportAddress(scope, report, asked)} served={served} narrowed={narrowed} course={course} accounts={accounts} actions={rows} />
        </div>
      )}
      <ReportSchedules scope={scope} schedules={schedules} told={told} onChange={(there) => setArranging({ there })} />
      <ReportFiles files={files} />
      {exports ? <ScheduleDialog open={arranging !== null} scope={scope} report={report} choices={choicesOf(report, asked)} there={arranging?.there ?? null} onClose={() => setArranging(null)} /> : null}
      {writes ? <WriteDialog open={writing !== null} to={`/reports/scopes/${scope}/reports/${report.code}/messages`} choices={choicesOf(report, asked)} people={writing?.people ?? null} onClose={() => setWriting(null)} /> : null}
    </Stack>
  );
}
