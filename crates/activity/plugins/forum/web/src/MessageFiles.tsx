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

/** The files of a message: each opened in a tab of its own or saved and, while the message is written, taken away. */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import IconButton from "@mui/material/IconButton";
import Tooltip from "@mui/material/Tooltip";
import Typography from "@mui/material/Typography";

import { Icon } from "@kampus/ui";
import { FileThumbnail, signedUrl, sizeText, useAction, useI18n } from "@kampus/web/host/client";

import type { MessageFile } from "./forum";

/** The props of `MessageFiles`. */
export interface MessageFilesProps {
  /** What they are, for assistive technology. */
  readonly label: string;
  readonly files: readonly MessageFile[];
  /** Takes one away, while the message is written. */
  readonly onRemove?: (file: MessageFile) => void;
}

/** `<MessageFiles label="Files" files={message.files} />` */
export function MessageFiles({ label, files, onRemove }: MessageFilesProps) {
  const { t, language } = useI18n();
  const { run } = useAction();
  return (
    <Box component="ul" aria-label={label} sx={{ listStyle: "none", m: 0, p: 0, display: "flex", flexWrap: "wrap", gap: 1 }}>
      {files.map((file) => (
        <Box component="li" key={file.id} sx={{ display: "flex", alignItems: "center", gap: 0.5, p: 0.75, maxInlineSize: "100%", border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)" }}>
          <ButtonBase
            onClick={() => void run(async () => void window.open(await signedUrl(file.id), "_blank", "noopener"))}
            sx={{ minInlineSize: 0, gap: 1, textAlign: "start", borderRadius: "var(--k-shape-borderRadius)", "&:focus-visible": { outline: "2px solid var(--k-palette-primary-main)" } }}
          >
            {file.media_type.startsWith("image/") ? <FileThumbnail file={file.id} type={file.media_type} name="" size={36} /> : <Icon name="description" size="small" />}
            <Box component="span" sx={{ minInlineSize: 0 }}>
              <Typography component="span" variant="body2" sx={{ display: "block", fontWeight: 600, overflowWrap: "anywhere" }}>
                {file.name}
              </Typography>
              <Typography component="span" variant="caption" color="text.secondary">
                {sizeText(file.size, language)}
              </Typography>
            </Box>
          </ButtonBase>
          {onRemove ? (
            <Tooltip title={t("activity_forum.file.remove")}>
              <IconButton size="small" aria-label={t("activity_forum.file.remove.of", { name: file.name })} onClick={() => onRemove(file)}>
                <Icon name="close" size="small" />
              </IconButton>
            </Tooltip>
          ) : null}
        </Box>
      ))}
    </Box>
  );
}
