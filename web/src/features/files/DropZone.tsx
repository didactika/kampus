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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The place where files are dropped, or chosen from a button; what is done with them is for whoever uses it. */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useId, useRef, useState } from "react";

import { Button, Icon } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** The props of `DropZone`. */
export interface DropZoneProps {
  readonly label: string;
  readonly hint?: string;
  /** The types it takes, as an `accept` attribute does. */
  readonly accept?: string;
  readonly multiple?: boolean;
  /** Whether a file dropped or chosen is on its way. */
  readonly busy?: boolean;
  /** Whether nothing may be added, such as while the page is seen as another role. */
  readonly disabled?: boolean;
  /** The files dropped or chosen; one at most unless it takes several. */
  readonly onFiles: (files: readonly File[]) => void;
}

/** `<DropZone label="Files" accept="image/*" onFiles={add} multiple />` */
export function DropZone({ label, hint, accept, multiple = false, busy = false, disabled = false, onFiles }: DropZoneProps) {
  const { t } = useI18n();
  const id = useId();
  const input = useRef<HTMLInputElement>(null);
  const [over, setOver] = useState(false);
  const closed = busy || disabled;

  const add = (files: FileList | null) => {
    const chosen = Array.from(files ?? []).slice(0, multiple ? undefined : 1);
    if (!closed && chosen.length) onFiles(chosen);
  };

  return (
    <Box
      onDragOver={(event) => {
        event.preventDefault();
        setOver(!closed);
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
          {disabled ? t("error.viewing") : hint ?? (multiple ? t("files.drop.many") : t("files.drop.one"))}
        </Typography>
        <Button variant="outlined" icon="folder_open" busy={busy} disabled={disabled} onClick={() => input.current?.click()} aria-describedby={`${id}-label`}>
          {multiple ? t("files.choose.many") : t("files.choose.one")}
        </Button>
        <input
          ref={input}
          hidden
          type="file"
          accept={accept}
          multiple={multiple}
          onChange={(event) => {
            add(event.target.files);
            // Emptied, so the same file corrected may be chosen again.
            event.target.value = "";
          }}
        />
      </Stack>
    </Box>
  );
}
