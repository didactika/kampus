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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * Where a message is written: its title when it starts a discussion, its text, its files and for whom it is. What was written
 * is not lost by leaving the page without saying so, and is sent once however many times the button is pressed.
 */

import Checkbox from "@mui/material/Checkbox";
import FormControlLabel from "@mui/material/FormControlLabel";
import FormHelperText from "@mui/material/FormHelperText";
import Stack from "@mui/material/Stack";
import { useEffect, useId, useRef, useState } from "react";

import { Button, MultiSelectField, TextField } from "@kampus/ui";
import { type Action, identifier, RichTextEditor, sizeText, UploadField, useI18n, useLeaveGuard } from "@kampus/web/host/client";

import type { MessageFile, Named } from "./forum";
import { MessageFiles } from "./MessageFiles";

/** What somebody wrote. */
export interface Written {
  readonly title: string;
  readonly body: string;
  readonly files: readonly MessageFile[];
  readonly groups: readonly string[];
  readonly private: boolean;
}

/** Nothing written yet. */
const NOTHING: Written = { title: "", body: "", files: [], groups: [], private: false };

/** The props of `Composer`. */
export interface ComposerProps {
  /** What is written, for assistive technology. */
  readonly label: string;
  /** The scope of the course module, where its files go. */
  readonly scope: string;
  /** How many files a message takes and how large, in megabytes. */
  readonly takes: { readonly max_files: number; readonly max_file_mb: number };
  /** Whether it has a title. */
  readonly titled?: boolean;
  /** The groups it may be for, and whether it may be for everybody. */
  readonly groups?: { readonly of: readonly Named[]; readonly everybody: boolean };
  /** Whoever it may be for alone. */
  readonly alone?: string | null;
  /** What it starts with: a message being changed. */
  readonly start?: Partial<Written>;
  /** What is said under it, such as until when it may be changed. */
  readonly hint?: string;
  /** The text of the button that sends it, and its icon. */
  readonly submit: string;
  readonly icon?: string;
  /** The change that sends it: whether it runs and what was wrong with it. */
  readonly action: Pick<Action, "busy" | "problems" | "forget">;
  /** Sends it, with what names this sending; answers whether it was done. */
  readonly onSend: (written: Written, key: string) => Promise<boolean>;
  readonly onCancel: () => void;
  /** Told whether it holds something that would be lost. */
  readonly onDirty: (dirty: boolean) => void;
}

/** Whether a text of the editor says something. */
const says = (html: string): boolean => html.replace(/<[^>]*>|&nbsp;/g, "").trim() !== "";

/** `<Composer label="Your answer" scope={scope} takes={forum} submit="Answer" action={action} onSend={send} onCancel={close} />` */
export function Composer({ label, scope, takes, titled = false, groups, alone, start, hint, submit, icon = "send", action, onSend, onCancel, onDirty }: ComposerProps) {
  const { t, language } = useI18n();
  const [from] = useState<Written>(() => ({ ...NOTHING, ...start }));
  const [written, setWritten] = useState(from);
  const [sending, setSending] = useState(0);
  const [sent, setSent] = useState(false);
  const key = useRef("");
  const help = useId();
  const { busy, problems, forget } = action;
  const dirty = !sent && JSON.stringify(written) !== JSON.stringify(from);
  const guard = useLeaveGuard(dirty);
  useEffect(() => {
    onDirty(dirty);
    return () => onDirty(false);
  }, [dirty, onDirty]);

  const change = (what: Partial<Written>, field: string) => {
    forget(field);
    setWritten((now) => ({ ...now, ...what }));
  };
  const choosing = groups !== undefined && groups.of.length > 0 && (groups.everybody || groups.of.length > 1);
  const empty = !says(written.body) && written.files.length === 0;
  const ready = !empty && (!titled || written.title.trim() !== "") && !(choosing && !groups.everybody && written.groups.length === 0);
  const send = async () => {
    key.current ||= identifier();
    // The groups of whoever has one only are not asked.
    const own = groups && !groups.everybody && groups.of.length === 1 ? groups.of.map((group) => group.id) : written.groups;
    setSent(true);
    if (!(await onSend({ ...written, groups: own }, key.current))) setSent(false);
  };
  const refuse = (file: File) => (file.size > takes.max_file_mb * 1024 * 1024 ? t("activity_forum.file.large", { size: sizeText(takes.max_file_mb * 1024 * 1024, language) }) : undefined);
  const full = written.files.length + sending >= takes.max_files;

  return (
    <Stack
      component="form"
      aria-label={label}
      spacing={2}
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (ready && !busy && sending === 0) void send();
      }}
    >
      {titled ? (
        <TextField label={t("activity_forum.title")} required autoFocus value={written.title} onChange={(event) => change({ title: event.target.value }, "title")} inputProps={{ maxLength: 255 }} error={problems["title"]} />
      ) : null}
      {choosing ? (
        <MultiSelectField
          label={t("activity_forum.for")}
          options={groups.of.map((group) => ({ value: group.id, label: group.name ?? "" }))}
          value={written.groups}
          onChange={(chosen) => change({ groups: chosen }, "groups")}
          placeholder={groups.everybody ? t("activity_forum.for.everybody") : t("activity_forum.for.choose")}
          hint={t(groups.everybody ? "activity_forum.for.hint.everybody" : "activity_forum.for.hint")}
          error={problems["groups"]}
          required={!groups.everybody}
        />
      ) : null}
      <div>
        <RichTextEditor label={titled ? t("activity_forum.text") : label} value={written.body} onChange={(body) => change({ body }, "body")} />
        {problems["body"] ? <FormHelperText error>{problems["body"]}</FormHelperText> : null}
      </div>
      {written.files.length ? <MessageFiles label={t("activity_forum.files")} files={written.files} onRemove={(gone) => change({ files: written.files.filter((file) => file.id !== gone.id) }, "files")} /> : null}
      {takes.max_files > 0 && !full ? (
        <UploadField
          area="activity_forum.files"
          scope={scope}
          label={t("activity_forum.files.add")}
          hint={t("activity_forum.files.hint", { n: takes.max_files, size: sizeText(takes.max_file_mb * 1024 * 1024, language) })}
          multiple={takes.max_files > 1}
          leaves
          refuse={refuse}
          onSending={setSending}
          onUploaded={(file) => setWritten((now) => ({ ...now, files: [...now.files, { id: file.id, name: file.name, media_type: file.media_type, size: file.size }] }))}
        />
      ) : null}
      {problems["files"] ? <FormHelperText error>{problems["files"]}</FormHelperText> : null}
      {alone ? (
        <FormControlLabel control={<Checkbox checked={written.private} onChange={(_, on) => change({ private: on }, "private")} />} label={t("activity_forum.alone", { name: alone })} />
      ) : null}
      <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 1 }}>
        <Button type="submit" variant="filled" icon={icon} busy={busy} disabled={!ready || sending > 0} aria-describedby={hint ? help : undefined}>
          {submit}
        </Button>
        <Button variant="text" disabled={busy} onClick={onCancel}>
          {t("activity_forum.cancel")}
        </Button>
        {hint ? <FormHelperText id={help}>{hint}</FormHelperText> : null}
      </Stack>
      {guard}
    </Stack>
  );
}
