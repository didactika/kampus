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
 * The grade of a piece of work and what is said of it, saved with the next one to follow, or the work given back to go on
 * with it. Whoever only looks reads it.
 */

import Alert from "@mui/material/Alert";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useEffect, useRef, useState } from "react";

import { Button, SectionCard, TextField } from "@kampus/ui";
import { browserApi, FormDialog, RichText, RichTextEditor, UploadField, useAction, useDraft, useGo, useI18n, useLeaveGuard, useViewing, versioned } from "@kampus/web/host/client";

import type { HandedFile, Reviewing, Rules } from "./assignment";
import { HandedFiles } from "./HandedFiles";

/** The props of `GradeForm`. */
export interface GradeFormProps {
  readonly module: string;
  readonly scope: string;
  readonly rules: Rules;
  readonly grades: boolean;
  readonly own: boolean;
  readonly reviewing: Reviewing;
  /** The address of the next one, when there is one, and that of the list. */
  readonly next: string | null;
  readonly list: string;
}

/** Whether the page was reached by saving the one before, so the grade is written at once. */
let onTheWay = false;

/** What is being said. */
interface Saying {
  readonly value: string;
  readonly feedback: string;
  readonly files: readonly HandedFile[];
}

/** `<GradeForm module={id} scope={scope} rules={rules} grades own={false} reviewing={work} next={address} list={address} />` */
export function GradeForm({ module, scope, rules, grades, own, reviewing, next, list }: GradeFormProps) {
  const { t, date, number } = useI18n();
  const viewing = useViewing();
  const go = useGo();
  const { mark, key, state, version } = reviewing;
  const { draft, change, dirty, settle } = useDraft<Saying>({ value: mark?.value ?? "", feedback: mark?.feedback ?? "", files: mark?.files ?? [] });
  const [adding, setAdding] = useState(false);
  const [sending, setSending] = useState(0);
  const [note, setNote] = useState<string | null>(null);
  // The version of the last answer, until the page is read again.
  const answered = useRef(0);
  const guard = useLeaveGuard(dirty);
  const { busy, run, problems, forget } = useAction({
    refresh: true,
    stale: t("activity_assignment.failed.work_changed"),
    words: {
      "activity_assignment.grade_invalid": t("activity_assignment.failed.grade"),
      "activity_assignment.nothing_to_return": t("activity_assignment.failed.work_changed"),
      "activity_assignment.note_too_long": t("activity_assignment.failed.note"),
      "records.locked": t("activity_assignment.failed.locked"),
    },
  });
  const max = rules.max_grade;
  const wrong = draft.value !== "" && !(Number(draft.value) >= 0 && Number(draft.value) <= Number(max ?? 0));
  const ready = grades && !viewing && !busy && sending === 0 && !wrong;
  const address = `/activity_assignment/assignments/${module}/submissions/${key}`;

  /** Saves what was changed, and answers whether all is saved. */
  const save = (done: string | undefined, refresh: boolean): Promise<boolean> => {
    if (!dirty) return Promise.resolve(true);
    const body = { work_version: version, value: draft.value === "" ? null : draft.value, feedback: draft.feedback || null, files: draft.files.map((file) => file.id) };
    return run(
      async () => {
        const now = await browserApi<Reviewing>(`${address}/grade`, { method: "PUT", body, headers: versioned(Math.max(mark?.version ?? 0, answered.current)) });
        answered.current = now.mark?.version ?? 0;
        settle(draft);
      },
      { done, refresh },
    );
  };
  const onward = async () => {
    if (ready && (await save(next ? t("activity_assignment.saved") : t("activity_assignment.saved.last"), false))) {
      onTheWay = next !== null;
      go(next ?? list);
    }
  };
  const giveBack = async () => {
    const body = { work_version: version, note: note?.trim() || null };
    if (await run(() => browserApi(`${address}/return`, { method: "POST", body }), { done: t("activity_assignment.given_back") })) setNote(null);
  };

  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (onTheWay) field.current?.focus();
    onTheWay = false;
  }, []);

  const latest = useRef(onward);
  latest.current = onward;
  useEffect(() => {
    if (!grades) return undefined;
    const press = (event: KeyboardEvent) => {
      if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey) || event.repeat) return;
      // Before the editor, which would write a new line; a dialog over the page has its own buttons.
      if (document.querySelector("[role=dialog]")) return;
      event.preventDefault();
      event.stopPropagation();
      void latest.current();
    };
    window.addEventListener("keydown", press, true);
    return () => window.removeEventListener("keydown", press, true);
  }, [grades]);

  const said = mark ? (
    <Typography variant="caption" color="text.secondary" suppressHydrationWarning>
      {t(mark.by ? "activity_assignment.by" : "activity_assignment.by.nobody", { name: mark.by?.name ?? "", date: date(mark.graded_at) })}
    </Typography>
  ) : null;
  const elsewhere = mark?.counts ? <Alert severity="info">{t("activity_assignment.counts.other", { value: number(mark.counts) })}</Alert> : null;

  if (!grades) {
    return (
      <SectionCard dense icon="grading" title={t(max ? "activity_assignment.grade" : "activity_assignment.feedback")}>
        <Stack spacing={1.5}>
          {own ? <Typography variant="body2">{t("activity_assignment.own")}</Typography> : null}
          {mark?.value && max ? (
            <Typography variant="h3" component="p">
              {t("activity_assignment.grade.of", { value: number(mark.value), max: number(max) })}
            </Typography>
          ) : null}
          {elsewhere}
          {mark?.feedback ? <RichText html={mark.feedback} sx={{ overflowWrap: "anywhere" }} /> : null}
          {mark?.files.length ? <HandedFiles label={t("activity_assignment.feedback.files")} files={mark.files} /> : null}
          {mark || own ? said : <Typography variant="body2">{t("activity_assignment.ungraded")}</Typography>}
        </Stack>
      </SectionCard>
    );
  }
  return (
    <SectionCard dense icon="grading" title={t(max ? "activity_assignment.grade" : "activity_assignment.feedback")}>
      <Stack component="form" method="post" noValidate spacing={2} onSubmit={(event) => (event.preventDefault(), void onward())}>
        {elsewhere}
        {max ? (
          <TextField
            label={t("activity_assignment.grade.field", { max: number(max) })}
            type="number"
            inputRef={field}
            width="number"
            value={draft.value}
            inputProps={{ min: 0, max: Number(max), step: "any", inputMode: "decimal" }}
            error={wrong ? t("activity_assignment.failed.grade.range", { max: number(max) }) : problems["value"]}
            onChange={(event) => {
              forget("value");
              change((now) => ({ ...now, value: event.target.value }));
            }}
          />
        ) : null}
        <Stack spacing={0.75}>
          <Typography variant="subtitle2">{t("activity_assignment.feedback")}</Typography>
          <RichTextEditor label={t("activity_assignment.feedback")} value={draft.feedback} onChange={(feedback) => change((now) => ({ ...now, feedback }))} />
        </Stack>
        {draft.files.length ? <HandedFiles label={t("activity_assignment.feedback.files")} files={draft.files} onRemove={(gone) => change((now) => ({ ...now, files: now.files.filter((file) => file.id !== gone.id) }))} /> : null}
        {adding ? (
          <UploadField area="activity_assignment.feedback" scope={scope} label={t("activity_assignment.feedback.files.add")} multiple leaves onSending={setSending} onUploaded={(file) => change((now) => ({ ...now, files: [...now.files, file] }))} />
        ) : (
          <Button variant="text" size="small" icon="attach_file" disabled={viewing} onClick={() => setAdding(true)} sx={{ alignSelf: "flex-start" }}>
            {t("activity_assignment.feedback.attach")}
          </Button>
        )}
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
          <Button type="submit" variant="filled" icon="check" busy={busy} disabled={!ready} aria-keyshortcuts="Control+Enter" title={t("activity_assignment.save.keys")}>
            {t(next ? "activity_assignment.save.next" : "activity_assignment.save.last")}
          </Button>
          {next ? (
            <Button variant="outlined" disabled={!ready || !dirty} onClick={() => void save(t("activity_assignment.saved"), true)}>
              {t("activity_assignment.save")}
            </Button>
          ) : null}
        </Stack>
        {said}
        {state === "submitted" ? (
          <Button variant="text" size="small" icon="undo" disabled={busy || viewing} onClick={() => setNote("")} sx={{ alignSelf: "flex-start" }}>
            {t("activity_assignment.give_back")}
          </Button>
        ) : null}
      </Stack>
      <FormDialog open={note !== null} title={t("activity_assignment.give_back.title", { name: reviewing.person.name })} lead={t("activity_assignment.give_back.lead")} submit={t("activity_assignment.give_back.submit")} icon="undo" busy={busy} onSubmit={() => void giveBack()} onClose={() => setNote(null)}>
        <TextField label={t("activity_assignment.give_back.note")} multiline minRows={3} value={note ?? ""} inputProps={{ maxLength: 2000 }} onChange={(event) => setNote(event.target.value)} />
      </FormDialog>
      {guard}
    </SectionCard>
  );
}
