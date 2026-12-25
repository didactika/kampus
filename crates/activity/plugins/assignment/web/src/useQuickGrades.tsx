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
 * Grading in the list: a field for the grade of each person, through all its pages, and a bar that saves them together.
 * Those that could not be kept stay written, each with why.
 */

import OutlinedInput from "@mui/material/OutlinedInput";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { type KeyboardEvent, type ReactNode, useState } from "react";

import { ChangesBar, useToast } from "@kampus/ui";
import { useAction, useI18n, useLeaveGuard, useViewing } from "@kampus/web/host/client";

import type { Worker } from "./assignment";
import { giveGrades, gradeOf, type Refused } from "./grades";

/** A grade being written, with the person as the list had them then. */
interface Writing {
  readonly one: Worker;
  readonly text: string;
}

/** What `useQuickGrades` gives. */
export interface QuickGrades {
  /** Whether grades are being written. */
  readonly open: boolean;
  /** Begins. */
  readonly begin: () => void;
  /** The field for the grade of somebody. */
  readonly field: (one: Worker) => ReactNode;
  /** The bar that saves them, and what asks before they are lost. */
  readonly bar: ReactNode;
}

/** Goes to the grade before or after, as in a sheet. */
function move(event: KeyboardEvent<HTMLElement>) {
  const step = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" || event.key === "Enter" ? 1 : 0;
  if (!step || event.ctrlKey || event.metaKey) return;
  event.preventDefault();
  const fields = [...document.querySelectorAll<HTMLInputElement>("input[data-quick-grade]")];
  const other = fields[fields.indexOf(event.target as HTMLInputElement) + step];
  other?.focus();
  other?.select();
}

/** `const quick = useQuickGrades(module, max, page.items)` */
export function useQuickGrades(module: string, max: string | number, people: readonly Worker[]): QuickGrades {
  const { t, number } = useI18n();
  const toast = useToast();
  const viewing = useViewing();
  const { busy, run } = useAction({ refresh: true });
  const [open, setOpen] = useState(false);
  const [writing, setWriting] = useState<ReadonlyMap<string, Writing>>(new Map());
  const [refused, setRefused] = useState<ReadonlyMap<string, Refused>>(new Map());
  const usual = (one: Worker) => (one.grade ?? "").replace(".", number(0.5).charAt(1));
  const wrong = [...writing.values()].filter(({ text }) => !gradeOf(text, max)).length;
  const guard = useLeaveGuard(writing.size > 0);

  const write = (one: Worker, text: string) => {
    setRefused((now) => new Map([...now].filter(([key]) => key !== one.key)));
    setWriting((now) => {
      const next = new Map(now);
      if (text.trim() === usual(one)) next.delete(one.key);
      else next.set(one.key, { one, text });
      return next;
    });
  };
  const save = () =>
    run(async () => {
      // What the list shows now is what they looked at, also when it was read again since they wrote.
      const shown = new Map(people.map((one) => [one.key, one]));
      const grades = [...writing.values()].map(({ one: before, text }) => {
        const one = shown.get(before.key) ?? before;
        return { key: one.key, work_version: one.work_version, version: one.grade_version, value: gradeOf(text, max)?.value ?? null };
      });
      const failed = await giveGrades(module, grades);
      setRefused(failed);
      setWriting((now) => new Map([...now].filter(([key]) => failed.has(key))));
      const kept = grades.length - failed.size;
      if (kept) toast(t("activity_assignment.quick.saved", { n: kept }), "success");
      if (failed.size) toast(t("activity_assignment.quick.failed", { n: failed.size }), "danger");
    });
  const end = () => {
    setWriting(new Map());
    setRefused(new Map());
    setOpen(false);
  };

  return {
    open,
    begin: () => setOpen(true),
    field: (one) => {
      const text = writing.get(one.key)?.text ?? usual(one);
      const why = gradeOf(text, max) ? refused.get(one.key) : "out_of_range";
      const id = `grade-${one.key}`;
      return (
        <Stack spacing={0.5} sx={{ alignItems: "flex-end" }}>
          <Stack direction="row" spacing={1} sx={{ alignItems: "center" }}>
            <OutlinedInput
              size="small"
              value={text}
              error={Boolean(why)}
              disabled={busy || viewing}
              onChange={(event) => write(one, event.target.value)}
              onKeyDown={move}
              inputProps={{ "aria-label": t("activity_assignment.quick.of", { name: one.name }), "aria-invalid": why ? true : undefined, "aria-describedby": why ? id : undefined, "data-quick-grade": "", inputMode: "decimal", autoComplete: "off" }}
              sx={{ inlineSize: "5.5rem", "& input": { textAlign: "end", py: 0.75 } }}
            />
            <Typography variant="body2" color="text.secondary" sx={{ whiteSpace: "nowrap" }}>
              {t("activity_assignment.quick.max", { max: number(max) })}
            </Typography>
          </Stack>
          {why ? (
            <Typography id={id} variant="caption" color="error" sx={{ maxInlineSize: "14rem", textAlign: "end" }}>
              {t(`activity_assignment.refused.${why}`, { max: number(max) })}
            </Typography>
          ) : null}
        </Stack>
      );
    },
    bar: (
      <>
        <ChangesBar
          open={open}
          label={t("activity_assignment.quick")}
          message={t(wrong ? "activity_assignment.quick.wrong" : writing.size ? "activity_assignment.quick.pending" : "activity_assignment.quick.none", { n: wrong || writing.size })}
          saveLabel={t("activity_assignment.save")}
          discardLabel={t(writing.size ? "activity_assignment.cancel" : "activity_assignment.quick.end")}
          dirty={writing.size > 0 && !wrong}
          busy={busy}
          onSave={() => void save()}
          onDiscard={end}
        />
        {guard}
      </>
    ),
  };
}
