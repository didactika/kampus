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
 * The work of whoever hands in: written and saved here with its files, handed in with one button and, once it is, read as
 * it went with what may still be done of it. What keeps it from being handed in is said before it is tried.
 */

import Alert from "@mui/material/Alert";
import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRef, useState } from "react";

import { Button, SectionCard } from "@kampus/ui";
import { browserApi, EmptyState, RichText, RichTextEditor, sizeText, UploadField, useAction, useDraft, useI18n, useLeaveGuard, useViewing, versioned } from "@kampus/web/host/client";

import { type Assignment, type HandedFile, isOf, lackOf, type Mine, type Rules, wordsIn } from "./assignment";
import { HandedFiles } from "./HandedFiles";

/** The props of `MyWork`. */
export interface MyWorkProps {
  readonly module: string;
  /** The scope of the course module, where its files go. */
  readonly scope: string;
  readonly mine: Mine;
  readonly rules: Rules;
  /** When it opens for the person, when it has a date. */
  readonly opens: string | null;
}

/** What is being written. */
interface Writing {
  readonly text: string;
  readonly files: readonly HandedFile[];
  readonly declared: boolean;
}

/** `<MyWork module={id} scope={scope} mine={mine} rules={rules} opens={date} />` */
export function MyWork({ module, scope, mine, rules, opens }: MyWorkProps) {
  const { t, language, date, number } = useI18n();
  const viewing = useViewing();
  const { work, closed } = mine;
  const saved: Writing = { text: work?.text ?? "", files: work?.files ?? [], declared: work?.declared ?? false };
  const { draft, change, dirty, discard, settle } = useDraft<Writing>(saved);
  const [changing, setChanging] = useState(false);
  const [sending, setSending] = useState(0);
  // The version of the last answer, until the page is read again.
  const answered = useRef(0);
  const { busy, run } = useAction({
    refresh: true,
    stale: t("activity_assignment.failed.changed"),
    words: {
      "activity_assignment.not_open": t("activity_assignment.closed.not_open"),
      "activity_assignment.ended": t("activity_assignment.closed.ended"),
      "activity_assignment.handed_in": t("activity_assignment.closed.handed_in"),
      "activity_assignment.graded": t("activity_assignment.closed.graded"),
      "activity_assignment.empty": t("activity_assignment.lack.empty"),
      "activity_assignment.text_too_long": t("activity_assignment.failed.text"),
      "activity_assignment.too_many_words": t("activity_assignment.failed.words"),
      "activity_assignment.too_many_files": t("activity_assignment.failed.files"),
      "activity_assignment.file_too_large": t("activity_assignment.failed.size"),
      "activity_assignment.file_kind": t("activity_assignment.failed.kind"),
      "activity_assignment.declaration_needed": t("activity_assignment.lack.declaration"),
    },
  });
  const editing = closed === null && (work?.state !== "submitted" || changing);
  const guard = useLeaveGuard(editing && dirty);

  const save = (handIn: boolean) =>
    run(
      async () => {
        const body = { text: draft.text || null, files: draft.files.map((file) => file.id), declared: draft.declared, hand_in: handIn };
        const now = await browserApi<Assignment>(`/activity_assignment/assignments/${module}/work`, { method: "PUT", body, headers: versioned(Math.max(mine.version, answered.current)) });
        answered.current = now.mine?.version ?? 0;
        settle(draft);
        setChanging(false);
      },
      { done: t(handIn ? "activity_assignment.handed_in.done" : "activity_assignment.draft.done") },
    );
  const takeBack = () => run(() => browserApi(`/activity_assignment/assignments/${module}/work/take-back`, { method: "POST" }), { done: t("activity_assignment.taken_back") });

  const size = sizeText(rules.max_file_size, language);
  const kinds = rules.file_kinds.join(", ");
  const refuse = (file: File) => {
    if (!isOf(file.name, rules.file_kinds)) return t("activity_assignment.refused.kind", { kinds });
    return file.size > rules.max_file_size ? t("activity_assignment.refused.size", { size }) : undefined;
  };
  const taken = [
    rules.text ? (rules.max_words ? t("activity_assignment.taken.words", { n: rules.max_words }) : t("activity_assignment.taken.text")) : "",
    rules.max_files ? t("activity_assignment.taken.files", { n: rules.max_files, size }) : "",
    rules.max_files && kinds ? t("activity_assignment.taken.kinds", { kinds }) : "",
  ].filter(Boolean);
  const words = rules.text ? wordsIn(draft.text) : 0;
  const lack = lackOf(rules, draft, sending);

  /** The work as it was handed in, or as it was left. */
  const kept = work ? (
    <Stack spacing={2.5}>
      {work.text ? <RichText html={work.text} sx={{ maxInlineSize: "75ch", overflowWrap: "anywhere" }} /> : null}
      {work.files.length ? <HandedFiles label={t("activity_assignment.files")} files={work.files} /> : null}
      {closed === "ended" && work.state !== "submitted" ? <Alert severity="warning">{t("activity_assignment.closed.ended.draft")}</Alert> : null}
      {closed === null || mine.may_take_back ? (
        <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1 }}>
          {closed === null ? (
            <Button variant="outlined" icon="edit" disabled={busy || viewing} onClick={() => setChanging(true)}>
              {t("activity_assignment.change")}
            </Button>
          ) : null}
          {mine.may_take_back ? (
            <Button variant={closed === null ? "text" : "outlined"} icon="undo" busy={busy} disabled={viewing} onClick={() => void takeBack()}>
              {t("activity_assignment.take_back")}
            </Button>
          ) : null}
        </Stack>
      ) : null}
    </Stack>
  ) : (
    <EmptyState compact icon={closed === "not_open" ? "schedule" : "event_busy"} message={closed === "not_open" && opens ? t("activity_assignment.closed.until", { date: date(opens) }) : t(`activity_assignment.closed.${closed ?? "ended"}`)} />
  );

  return (
    <SectionCard icon="assignment" title={t("activity_assignment.mine")} lead={editing || closed === "not_open" ? taken.join(" ") : undefined}>
      {work?.state === "returned" && editing ? (
        <Alert severity="info" sx={{ mb: 2.5 }}>
          {work.returned_note ? t("activity_assignment.returned.note", { note: work.returned_note }) : t("activity_assignment.returned")}
        </Alert>
      ) : null}
      {editing ? (
        <Stack component="form" method="post" spacing={2.5} onSubmit={(event) => (event.preventDefault(), void save(true))}>
          {rules.text ? (
            <Stack spacing={0.75}>
              <Typography variant="subtitle2">{t("activity_assignment.text")}</Typography>
              <RichTextEditor label={t("activity_assignment.text")} value={draft.text} onChange={(text) => change((now) => ({ ...now, text }))} />
              <Typography variant="caption" color={lack === "words" ? "error" : "text.secondary"}>
                {rules.max_words ? t("activity_assignment.words.of", { n: number(words), max: number(rules.max_words) }) : t("activity_assignment.words", { n: words })}
              </Typography>
            </Stack>
          ) : null}
          {rules.max_files ? (
            <Stack spacing={1}>
              {rules.text ? <Typography variant="subtitle2">{t("activity_assignment.files")}</Typography> : null}
              {draft.files.length ? <HandedFiles label={t("activity_assignment.files")} files={draft.files} onRemove={(gone) => change((now) => ({ ...now, files: now.files.filter((file) => file.id !== gone.id) }))} /> : null}
              {draft.files.length < rules.max_files ? (
                <UploadField
                  area="activity_assignment.work"
                  scope={scope}
                  label={t("activity_assignment.files.add", { n: rules.max_files })}
                  accept={rules.file_kinds.map((kind) => `.${kind}`).join(",") || undefined}
                  multiple={rules.max_files > 1}
                  leaves
                  refuse={refuse}
                  onSending={setSending}
                  onUploaded={(file) => change((now) => ({ ...now, files: [...now.files, file] }))}
                />
              ) : null}
            </Stack>
          ) : null}
          {rules.asks_declaration ? (
            <FormControlLabel control={<Checkbox checked={draft.declared} onChange={(event) => change((now) => ({ ...now, declared: event.target.checked }))} />} label={rules.declaration ?? t("activity_assignment.declaration")} sx={{ alignItems: "flex-start", "& .MuiFormControlLabel-label": { pt: 1.125, maxInlineSize: "70ch" } }} />
          ) : null}
          <Stack direction="row" useFlexGap sx={{ flexWrap: "wrap", gap: 1, alignItems: "center" }}>
            <Button type="submit" variant="filled" icon="send" busy={busy} disabled={viewing || lack !== null}>
              {t("activity_assignment.hand_in")}
            </Button>
            {rules.drafts ? (
              <Button variant="outlined" icon="save" disabled={busy || viewing || !dirty || sending > 0} onClick={() => void save(false)}>
                {t("activity_assignment.draft.save")}
              </Button>
            ) : null}
            {changing ? (
              <Button variant="text" disabled={busy} onClick={() => (discard(), setChanging(false))}>
                {t("activity_assignment.cancel")}
              </Button>
            ) : null}
            {lack ? (
              <Typography variant="body2" color="text.secondary" role="status">
                {t(`activity_assignment.lack.${lack}`, { n: lack === "words" ? rules.max_words ?? 0 : rules.max_files })}
              </Typography>
            ) : null}
          </Stack>
        </Stack>
      ) : (
        kept
      )}
      {guard}
    </SectionCard>
  );
}
