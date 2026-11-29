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

/** Where a message is written: its text, the files attached to it, and the button that sends it. */

import Box from "@mui/material/Box";
import Chip from "@mui/material/Chip";
import IconButton from "@mui/material/IconButton";
import InputBase from "@mui/material/InputBase";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useId, useRef, useState } from "react";

import { Icon } from "@kampus/ui";

import { ApiError } from "../../api/problem";
import { useI18n } from "../../i18n/I18nProvider";
import { sizeText, uploadFile, type FileView } from "../files/upload";
import { richOf } from "./types";

/** The area of the files of messages, and the most one message carries. */
const AREA = "notify.message";
const MOST_FILES = 10;

/** The props of `Composer`. */
export interface ComposerProps {
  /** The scope files are uploaded for: the campus of the person. */
  readonly scope: string;
  /** Why nothing may be written here, when so. */
  readonly closed?: string | null;
  /** Sends a message; answers whether it was sent. */
  readonly onSend: (body: string, files: readonly string[]) => Promise<boolean>;
}

/** `<Composer scope={campus} onSend={send} />` */
export function Composer({ scope, closed = null, onSend }: ComposerProps) {
  const { t, language } = useI18n();
  const id = useId();
  const picker = useRef<HTMLInputElement>(null);
  const [text, setText] = useState("");
  const [files, setFiles] = useState<readonly FileView[]>([]);
  const [uploading, setUploading] = useState<number | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const ready = (text.trim().length > 0 || files.length > 0) && uploading === null && !sending;

  async function attach(chosen: FileList | null) {
    setProblem(null);
    for (const file of Array.from(chosen ?? []).slice(0, MOST_FILES - files.length)) {
      setUploading(0);
      try {
        const sent = await uploadFile(file, { area: AREA, scope }, setUploading).done;
        setFiles((list) => [...list, sent]);
      } catch (error) {
        const code = error instanceof ApiError ? error.code : "";
        setProblem(
          code === "files.too_large" && error instanceof ApiError
            ? t("files.too_large", { size: sizeText(Number(error.params["max_size"] ?? 0), language) })
            : code === "files.type_not_allowed"
              ? t("files.type_not_allowed")
              : code === "files.quota_exceeded"
                ? t("files.quota_exceeded")
                : t("files.failed"),
        );
      } finally {
        setUploading(null);
      }
    }
    if (picker.current) picker.current.value = "";
  }

  async function send() {
    if (!ready) return;
    setSending(true);
    const sent = await onSend(richOf(text), files.map((file) => file.id));
    setSending(false);
    if (sent) {
      setText("");
      setFiles([]);
    }
  }

  if (closed) {
    return (
      <Typography color="text.secondary" variant="body2" sx={{ p: 2, textAlign: "center" }}>
        {closed}
      </Typography>
    );
  }
  return (
    <Box
      component="form"
      onSubmit={(event) => {
        event.preventDefault();
        void send();
      }}
      sx={{ borderBlockStart: 1, borderColor: "divider", p: 1.5 }}
    >
      {files.length ? (
        <Stack direction="row" spacing={0.75} sx={{ flexWrap: "wrap", rowGap: 0.75, mb: 1 }}>
          {files.map((file) => (
            <Chip key={file.id} size="small" label={`${file.name} · ${sizeText(file.size, language)}`} onDelete={() => setFiles((list) => list.filter((f) => f.id !== file.id))} deleteIcon={<Icon name="close" size="small" label={t("messages.file.remove", { name: file.name })} />} sx={{ maxInlineSize: "100%" }} />
          ))}
        </Stack>
      ) : null}
      {uploading !== null ? <LinearProgress variant="determinate" value={Math.round(uploading * 100)} aria-label={t("messages.file.sending")} sx={{ mb: 1, borderRadius: 1 }} /> : null}
      {problem ? (
        <Typography role="alert" variant="caption" color="error" component="p" sx={{ mb: 0.5 }}>
          {problem}
        </Typography>
      ) : null}
      <Stack direction="row" spacing={0.5} sx={{ alignItems: "flex-end" }}>
        <input ref={picker} type="file" hidden multiple onChange={(event) => void attach(event.target.files)} />
        <Tooltip title={t("messages.attach")}>
          <span>
            <IconButton aria-label={t("messages.attach")} disabled={uploading !== null || files.length >= MOST_FILES} onClick={() => picker.current?.click()}>
              <Icon name="attach_file" />
            </IconButton>
          </span>
        </Tooltip>
        <Box sx={{ flex: 1, minInlineSize: 0, border: 1, borderColor: "divider", borderRadius: 3, px: 1.5, py: 0.75, "&:focus-within": { borderColor: "primary.main", outline: 1, outlineColor: "primary.main" } }}>
          <Typography component="label" htmlFor={id} sx={{ position: "absolute", inlineSize: 1, blockSize: 1, overflow: "hidden", clipPath: "inset(50%)" }}>
            {t("messages.write")}
          </Typography>
          <InputBase
            id={id}
            multiline
            maxRows={6}
            fullWidth
            placeholder={t("messages.write")}
            value={text}
            onChange={(event) => setText(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
                event.preventDefault();
                void send();
              }
            }}
          />
        </Box>
        <Tooltip title={t("messages.send")}>
          <span>
            <IconButton type="submit" color="primary" aria-label={t("messages.send")} disabled={!ready}>
              <Icon name="send" />
            </IconButton>
          </span>
        </Tooltip>
      </Stack>
    </Box>
  );
}
