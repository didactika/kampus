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

/** The file of a material: seen in place when the browser shows it as a picture, a video or a sound, and opened. */

import Box from "@mui/material/Box";
import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Button } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { FileInPlace, shownAs } from "../../files/FileInPlace";
import { FileThumbnail } from "../../files/FileThumbnail";
import { downloadUrl, signedUrl } from "../../files/signed-url";
import { type FileView, sizeText } from "../../files/upload";
import { useAction } from "../../shell/useAction";

/** The props of `MaterialFile`. */
export interface MaterialFileProps {
  readonly file: FileView;
  /** Whether it is shown in the page when a browser can, or only offered to download. */
  readonly shown?: boolean;
}

/** `<MaterialFile file={file} />` */
export function MaterialFile({ file, shown = true }: MaterialFileProps) {
  const { t, language } = useI18n();
  const { busy, run } = useAction();
  const as = shown ? shownAs(file.media_type) : undefined;
  const open = () => run(async () => void window.open(await signedUrl(file.id), "_blank", "noopener"));
  const save = () => run(async () => window.location.assign(await downloadUrl(file.id)));
  return (
    <Card>
      <CardContent>
        <Stack spacing={2.5}>
          {as ? <FileInPlace file={file} as={as} /> : null}
          <Stack direction={{ xs: "column", sm: "row" }} spacing={2} sx={{ alignItems: { sm: "center" }, justifyContent: "space-between" }}>
            <Stack direction="row" spacing={1.5} sx={{ alignItems: "center", minInlineSize: 0 }}>
              {as ? null : <FileThumbnail file={file.id} type={file.media_type} name={file.name} size={96} />}
              <Box sx={{ minInlineSize: 0 }}>
                <Typography variant="subtitle1" sx={{ overflowWrap: "anywhere" }}>
                  {file.name}
                </Typography>
                <Typography variant="body2" color="text.secondary">
                  {sizeText(file.size, language)}
                </Typography>
              </Box>
            </Stack>
            {shown ? (
              <Stack direction="row" sx={{ alignItems: "center", flexWrap: "wrap", gap: 1 }}>
                <Button variant="outlined" icon="download" busy={busy} onClick={() => void save()}>
                  {t("activity.file.download")}
                </Button>
                <Button variant="filled" icon="open_in_new" busy={busy} onClick={() => void open()}>
                  {t("activity.file.open")}
                </Button>
              </Stack>
            ) : (
              <Button variant="filled" icon="download" busy={busy} onClick={() => void save()}>
                {t("activity.file.download")}
              </Button>
            )}
          </Stack>
        </Stack>
      </CardContent>
    </Card>
  );
}
