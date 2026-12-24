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
 * Where files are added: dropped on it or chosen from a button, each sent at once with its progress, and each that
 * could not be sent says why and may be sent again or taken away.
 */

import Box from "@mui/material/Box";
import IconButton from "@mui/material/IconButton";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useEffect, useId, useRef, useState } from "react";

import { Button, Icon } from "@kampus/ui";

import { explain } from "../../api/explain";
import { useI18n } from "../../i18n/I18nProvider";
import { useViewing } from "../view-as/Viewing";
import { type Destination, type FileView, sizeText, uploadFile, uploadWords } from "./upload";

/** A file being added. */
interface Item {
  readonly key: number;
  readonly file: File;
  readonly share: number;
  readonly state: "sending" | "done" | "failed";
  readonly problem?: string;
  readonly abort?: () => void;
}

/** The props of `UploadField`. */
export interface UploadFieldProps extends Destination {
  readonly label: string;
  readonly hint?: string;
  /** The types it takes, as an `accept` attribute does. */
  readonly accept?: string;
  readonly multiple?: boolean;
  /** Each file once it is complete. */
  readonly onUploaded: (file: FileView) => void;
}

let counter = 0;

/** `<UploadField area="activities.material" scope={course} label="Files" onUploaded={add} multiple />` */
export function UploadField({ area, scope, label, hint, accept, multiple = false, onUploaded }: UploadFieldProps) {
  const { t, language } = useI18n();
  const viewing = useViewing();
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [items, setItems] = useState<readonly Item[]>([]);
  const [over, setOver] = useState(false);
  const patch = (key: number, change: Partial<Item>) => setItems((list) => list.map((item) => (item.key === key ? { ...item, ...change } : item)));

  const problemOf = (failure: unknown): string => explain(t, failure, uploadWords(t, language, failure), t("files.failed")) ?? t("files.failed");

  // Leaving the page stops what is still being sent, which nobody would complete.
  const sending = useRef(new Map<number, () => void>());
  useEffect(() => {
    const running = sending.current;
    return () => {
      for (const stop of running.values()) stop();
    };
  }, []);

  function start(file: File, key = (counter += 1)) {
    const sent = uploadFile(file, { area, scope }, (share) => patch(key, { share }));
    sending.current.set(key, sent.abort);
    setItems((list) => [...list.filter((i) => i.key !== key), { key, file, share: 0, state: "sending", abort: sent.abort }]);
    sent.done.then(
      (made) => {
        sending.current.delete(key);
        patch(key, { state: "done", share: 1 });
        onUploaded(made);
      },
      (failure: unknown) => {
        sending.current.delete(key);
        patch(key, { state: "failed", problem: problemOf(failure) });
      },
    );
  }

  const add = (files: FileList | null) => {
    if (viewing) return;
    for (const file of Array.from(files ?? []).slice(0, multiple ? undefined : 1)) start(file);
  };

  return (
    <Stack spacing={1}>
      <Box
        onDragOver={(event) => {
          event.preventDefault();
          setOver(!viewing);
        }}
        onDragLeave={() => setOver(false)}
        onDrop={(event) => {
          event.preventDefault();
          setOver(false);
          add(event.dataTransfer.files);
        }}
        sx={{ border: 2, borderStyle: "dashed", borderColor: over ? "primary.main" : "divider", borderRadius: "var(--k-shape-large)", p: 2.5, textAlign: "center", bgcolor: over ? "color-mix(in srgb, var(--k-palette-primary-main) 6%, transparent)" : "transparent", transition: "background-color 120ms, border-color 120ms" }}
      >
        <Stack spacing={1} sx={{ alignItems: "center" }}>
          <Icon name="cloud_upload" />
          <Typography variant="body2" id={`${id}-label`} sx={{ fontWeight: 600 }}>
            {label}
          </Typography>
          <Typography variant="caption" color="text.secondary">
            {viewing ? t("error.viewing") : hint ?? (multiple ? t("files.drop.many") : t("files.drop.one"))}
          </Typography>
          <Button variant="outlined" icon="folder_open" disabled={viewing} onClick={() => input.current?.click()} aria-describedby={`${id}-label`}>
            {multiple ? t("files.choose.many") : t("files.choose.one")}
          </Button>
          <input ref={input} hidden type="file" accept={accept} multiple={multiple} onChange={(event) => { add(event.target.files); event.target.value = ""; }} />
        </Stack>
      </Box>
      {items.length ? (
        <Box component="ul" aria-label={t("files.list")} sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1 }}>
          {items.map((item) => (
            <Box component="li" key={item.key} sx={{ display: "flex", alignItems: "center", gap: 1.5, px: 1.5, py: 1, border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)" }}>
              <Icon name={item.state === "done" ? "check_circle" : item.state === "failed" ? "error" : "description"} size="small" />
              <Box sx={{ flex: 1, minInlineSize: 0 }}>
                <Typography variant="body2" noWrap sx={{ fontWeight: 600 }}>
                  {item.file.name}
                </Typography>
                {item.state === "sending" ? (
                  <LinearProgress variant="determinate" value={item.share * 100} aria-label={t("files.sending", { name: item.file.name })} sx={{ mt: 0.5 }} />
                ) : (
                  <Typography variant="caption" color={item.state === "failed" ? "error" : "text.secondary"} component="div" role={item.state === "failed" ? "alert" : undefined}>
                    {item.state === "failed" ? item.problem : sizeText(item.file.size, language)}
                  </Typography>
                )}
              </Box>
              {item.state === "failed" ? (
                <Tooltip title={t("files.again")}>
                  <IconButton size="small" aria-label={t("files.again.of", { name: item.file.name })} onClick={() => start(item.file, item.key)}>
                    <Icon name="refresh" size="small" />
                  </IconButton>
                </Tooltip>
              ) : null}
              {item.state !== "done" ? (
                <Tooltip title={t("files.cancel")}>
                  <IconButton
                    size="small"
                    aria-label={t("files.cancel.of", { name: item.file.name })}
                    onClick={() => {
                      item.abort?.();
                      setItems((list) => list.filter((i) => i.key !== item.key));
                    }}
                  >
                    <Icon name="close" size="small" />
                  </IconButton>
                </Tooltip>
              ) : null}
            </Box>
          ))}
        </Box>
      ) : null}
    </Stack>
  );
}
