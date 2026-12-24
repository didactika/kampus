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

/** The form of when a task that repeats is done: how often, at what time and of which time zone, or that it is stopped. */

import Alert from "@mui/material/Alert";
import FormControlLabel from "@mui/material/FormControlLabel";
import Switch from "@mui/material/Switch";
import { useMemo, useState } from "react";

import { SelectField, TextField } from "@kampus/ui";

import { browserApi, versioned } from "../../../api/browser";
import type { Schedule } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { FormDialog } from "../../shell/FormDialog";
import { useAction } from "../../shell/useAction";
import { CADENCES, type Cadence, cronOf, EVERY, repeatsOf, weekdayName } from "./cadence";

/** The days of the week, 0 for Sunday, from Monday. */
const WEEKDAYS = ["1", "2", "3", "4", "5", "6", "0"] as const;

/** `<ScheduleDialog schedule={schedule} name="Send the notifications" onClose={close} />` */
export function ScheduleDialog({ schedule, name, onClose }: { readonly schedule: Schedule; readonly name: string; readonly onClose: () => void }) {
  const { t, language } = useI18n();
  const { busy, run, problems, forget } = useAction({ refresh: true, stale: t("admin.schedules.conflict") });
  const [repeats, setRepeats] = useState(() => repeatsOf(schedule.cron));
  const [zone, setZone] = useState(schedule.time_zone);
  const [enabled, setEnabled] = useState(schedule.enabled);
  const zones = useMemo(() => [...new Set(["UTC", schedule.time_zone, ...Intl.supportedValuesOf("timeZone")])], [schedule.time_zone]);
  const set = (change: Partial<typeof repeats>) => {
    forget();
    setRepeats({ ...repeats, ...change });
  };
  const cron = cronOf(repeats);
  const timed = repeats.cadence === "daily" || repeats.cadence === "weekly";

  const save = () =>
    run(
      async () => {
        await browserApi(`/tasks/schedules/${schedule.id}`, { method: "PATCH", headers: versioned(schedule.version), body: { cron, time_zone: zone, enabled } });
        onClose();
      },
      { done: t("admin.schedules.saved"), words: { "tasks.cron_invalid": t("admin.schedules.rule.wrong"), "tasks.cron_never": t("admin.schedules.rule.never") } },
    );

  return (
    <FormDialog open title={name} lead={t("admin.schedules.change.lead")} submit={t("admin.schedules.save")} busy={busy} ready={cron !== null} onSubmit={() => void save()} onClose={onClose}>
      <FormControlLabel control={<Switch checked={enabled} onChange={(event) => setEnabled(event.target.checked)} />} label={t("admin.schedules.enabled")} />
      {enabled ? null : <Alert severity="warning">{t("admin.schedules.enabled.off")}</Alert>}
      <SelectField label={t("admin.schedules.cadence")} width="medium" value={repeats.cadence} onChange={(cadence) => set({ cadence: cadence as Cadence })} options={CADENCES.map((cadence) => ({ value: cadence, label: t(`admin.schedules.cadence.${cadence}`) }))} />
      {repeats.cadence === "minutes" ? (
        <SelectField label={t("admin.schedules.every")} width="medium" value={repeats.every} onChange={(every) => set({ every })} options={EVERY.map((every) => ({ value: every, label: t("admin.schedules.often.minutes", { n: Number(every) }) }))} />
      ) : null}
      {repeats.cadence === "hourly" ? (
        <TextField label={t("admin.schedules.minute")} hint={t("admin.schedules.minute.hint")} type="number" width="short" required value={repeats.minute} inputProps={{ min: 0, max: 59 }} onChange={(event) => set({ minute: event.target.value })} />
      ) : null}
      {repeats.cadence === "weekly" ? (
        <SelectField label={t("admin.schedules.weekday")} width="medium" value={repeats.weekday} onChange={(weekday) => set({ weekday })} options={WEEKDAYS.map((day) => ({ value: day, label: weekdayName(language, day) }))} />
      ) : null}
      {timed ? <TextField label={t("admin.schedules.time")} type="time" width="short" required value={repeats.time} onChange={(event) => set({ time: event.target.value })} /> : null}
      {repeats.cadence === "custom" ? (
        <TextField label={t("admin.schedules.rule")} hint={t("admin.schedules.rule.hint")} width="medium" required value={repeats.rule} error={problems["cron"]} inputProps={{ spellCheck: false, autoComplete: "off" }} onChange={(event) => set({ rule: event.target.value })} />
      ) : null}
      <SelectField label={t("admin.schedules.zone")} hint={t("admin.schedules.zone.hint")} width="medium" value={zone} onChange={setZone} options={zones.map((value) => ({ value, label: value.replaceAll("_", " ") }))} error={problems["time_zone"]} />
    </FormDialog>
  );
}
