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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * The dates of one person in an assignment, from the list and from their work: more time, or handing in closed for them
 * and opened again. What is written there is the dates that apply to them now, and only what is not as in the assignment
 * is kept as theirs.
 */

import Stack from "@mui/material/Stack";
import { type ReactNode, useState } from "react";

import { Button, TextField } from "@kampus/ui";
import { browserApi, FormDialog, type ItemAction, MomentField, useAction, useI18n, useViewing, versioned } from "@kampus/web/host/client";

import { type Dates, isPast, type OwnDates, ownOnes } from "./assignment";

/** Somebody whose dates may be others. */
export interface Dated {
  readonly key: string;
  readonly name: string;
  readonly own_dates?: OwnDates | null;
  readonly dates_version: number;
}

/** What is written of the dates of somebody. */
interface Writing {
  readonly who: Dated;
  readonly due_at: string | null;
  readonly cutoff_at: string | null;
  readonly reason: string;
}

/** What `useOwnDates` gives. */
export interface UseOwnDates {
  /** What may be done with the dates of somebody, for a menu; nothing for whoever may not. */
  readonly actions: (who: Dated) => readonly (ItemAction | false)[];
  /** The dialog where they are written. */
  readonly dialog: ReactNode;
}

/** `const dates = useOwnDates(module, { due_at, cutoff_at }, moves)`: the dates are those of the assignment. */
export function useOwnDates(module: string, dates: Dates, moves: boolean): UseOwnDates {
  const { t, date } = useI18n();
  const viewing = useViewing();
  const { busy, run, problems, forget } = useAction({
    refresh: true,
    stale: t("activity_assignment.dates.changed"),
    words: { "activity_assignment.dates_invalid": t("activity_assignment.dates.invalid") },
  });
  const [writing, setWriting] = useState<Writing | null>(null);

  const give = (who: Dated, body: Partial<OwnDates>, done: string) =>
    run(
      async () => {
        await browserApi(`/activity_assignment/assignments/${module}/submissions/${who.key}/dates`, { method: "PUT", headers: versioned(who.dates_version), body });
        setWriting(null);
      },
      { done },
    );
  const open = (who: Dated) => {
    forget();
    const own = who.own_dates;
    setWriting({ who, due_at: own?.due_at ?? dates.due_at ?? null, cutoff_at: (own?.closed ? null : own?.cutoff_at) ?? dates.cutoff_at ?? null, reason: own?.reason ?? "" });
  };
  const usual = (value: string | null | undefined) => (value ? t("activity_assignment.dates.usual", { date: date(value) }) : t("activity_assignment.dates.usual.none"));
  const field = (key: "due_at" | "cutoff_at") =>
    writing ? (
      <MomentField
        label={t(`activity_assignment.dates.${key}`)}
        hint={usual(dates[key])}
        value={writing[key]}
        error={problems[key]}
        onChange={(value) => {
          forget(key);
          setWriting({ ...writing, [key]: value });
        }}
      />
    ) : null;

  return {
    actions: (who) => {
      if (!moves || viewing) return [];
      const closed = who.own_dates?.closed === true;
      const over = isPast(dates.cutoff_at);
      return [
        { label: t(closed || over ? "activity_assignment.dates.open.until" : "activity_assignment.dates.change"), icon: "more_time", onSelect: () => open(who) },
        closed && !over && { label: t("activity_assignment.dates.open"), icon: "lock_open", onSelect: () => void give(who, { ...who.own_dates, cutoff_at: null, closed: false }, t("activity_assignment.dates.opened", { name: who.name })) },
        !closed && !(over && !who.own_dates?.cutoff_at) && { label: t("activity_assignment.dates.close"), icon: "lock", onSelect: () => void give(who, { ...who.own_dates, closed: true }, t("activity_assignment.dates.closed", { name: who.name })) },
      ];
    },
    dialog: (
      <FormDialog
        open={writing !== null}
        title={writing ? t("activity_assignment.dates.title", { name: writing.who.name }) : ""}
        lead={t("activity_assignment.dates.lead")}
        submit={t("activity_assignment.dates.save")}
        busy={busy}
        onSubmit={() => {
          if (writing) void give(writing.who, { ...ownOnes(writing, dates), closed: false, reason: writing.reason.trim() || null }, t("activity_assignment.dates.saved", { name: writing.who.name }));
        }}
        onClose={() => setWriting(null)}
        actions={
          writing?.who.own_dates ? (
            <Button variant="text" icon="undo" disabled={busy} onClick={() => void give(writing.who, {}, t("activity_assignment.dates.removed", { name: writing.who.name }))}>
              {t("activity_assignment.dates.remove")}
            </Button>
          ) : null
        }
      >
        {writing ? (
          <>
            <Stack direction="row" useFlexGap spacing={2} sx={{ flexWrap: "wrap" }}>
              {field("due_at")}
              {field("cutoff_at")}
            </Stack>
            <TextField label={t("activity_assignment.dates.reason")} hint={t("activity_assignment.dates.reason.hint")} multiline minRows={2} value={writing.reason} onChange={(event) => setWriting({ ...writing, reason: event.target.value })} />
          </>
        ) : null}
      </FormDialog>
    ),
  };
}
