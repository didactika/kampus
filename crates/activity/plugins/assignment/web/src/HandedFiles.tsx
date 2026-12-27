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
 * The files of a piece of work, or those given back with its grade: each opened, saved or, while the work is written,
 * taken away; one a browser can show is seen in place when it is asked for.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Icon } from "@kampus/ui";
import { downloadUrl, FileInPlace, FileThumbnail, shownAs, signedUrl, sizeText, useAction, useI18n } from "@kampus/web/host/client";

import type { HandedFile } from "./assignment";

/** The props of `HandedFiles`. */
export interface HandedFilesProps {
  /** What they are, for assistive technology. */
  readonly label: string;
  readonly files: readonly HandedFile[];
  /** Takes one away, while they may change. */
  readonly onRemove?: (file: HandedFile) => void;
  /** Whether those a browser can show are seen under their name, the first one from the start. */
  readonly seen?: boolean;
}

/** `<HandedFiles label="Files" files={work.files} seen />` */
export function HandedFiles({ label, files, onRemove, seen = false }: HandedFilesProps) {
  const { t, language } = useI18n();
  const { run } = useAction();
  const first = seen ? files.find((file) => shownAs(file.media_type)) : undefined;
  const [open, setOpen] = useState<string | null>(first?.id ?? null);
  return (
    <Box component="ul" aria-label={label} sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1 }}>
      {files.map((file) => {
        const as = seen ? shownAs(file.media_type) : undefined;
        const shown = as !== undefined && open === file.id;
        return (
          <Box component="li" key={file.id} sx={{ border: 1, borderColor: "divider", borderRadius: "var(--k-shape-large)", overflow: "hidden" }}>
            <Stack direction="row" spacing={1} sx={{ alignItems: "center", p: 1 }}>
              <ButtonBase
                aria-expanded={as ? shown : undefined}
                onClick={() => (as ? setOpen(shown ? null : file.id) : void run(async () => void window.open(await signedUrl(file.id), "_blank", "noopener")))}
                sx={{ flex: 1, minInlineSize: 0, justifyContent: "flex-start", gap: 1.5, textAlign: "start", borderRadius: "var(--k-shape-borderRadius)", "&:focus-visible": { outline: "2px solid var(--k-palette-primary-main)" } }}
              >
                <FileThumbnail file={file.id} type={file.media_type} name="" size={40} />
                <Box sx={{ flex: 1, minInlineSize: 0 }}>
                  <Typography variant="body2" sx={{ fontWeight: 600, overflowWrap: "anywhere" }}>
                    {file.name}
                  </Typography>
                  <Typography variant="caption" color="text.secondary">
                    {sizeText(file.size, language)}
                  </Typography>
                </Box>
                {as ? <Icon name={shown ? "keyboard_arrow_up" : "keyboard_arrow_down"} size="small" /> : null}
              </ButtonBase>
              <Tooltip title={t("activity_assignment.file.save")}>
                <IconButton size="small" aria-label={t("activity_assignment.file.save.of", { name: file.name })} onClick={() => void run(async () => window.location.assign(await downloadUrl(file.id)))}>
                  <Icon name="download" size="small" />
                </IconButton>
              </Tooltip>
              {onRemove ? (
                <Tooltip title={t("activity_assignment.file.remove")}>
                  <IconButton size="small" aria-label={t("activity_assignment.file.remove.of", { name: file.name })} onClick={() => onRemove(file)}>
                    <Icon name="delete" size="small" />
                  </IconButton>
                </Tooltip>
              ) : null}
            </Stack>
            {shown && as ? (
              <Box sx={{ p: 1, pt: 0 }}>
                <FileInPlace file={file} as={as} />
              </Box>
            ) : null}
          </Box>
        );
      })}
    </Box>
  );
}
