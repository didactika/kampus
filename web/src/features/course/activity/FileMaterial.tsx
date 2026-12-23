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

/** The file of a material: what it is, its thumbnail, and its content in another tab or on the device. */

import Card from "@mui/material/Card";
import CardContent from "@mui/material/CardContent";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

import { Button } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { FileThumbnail } from "../../files/FileThumbnail";
import { sizeText, type FileView } from "../../files/upload";
import { useAction } from "../../shell/useAction";

/** `<FileMaterial file={file} />` */
export function FileMaterial({ file }: { readonly file: Pick<FileView, "id" | "name" | "size"> }) {
  const { t, language } = useI18n();
  const { busy, run } = useAction();
  const open = () =>
    run(async () => {
      const signed = await browserApi<{ readonly url: string }>(`/files/files/${file.id}/url`, { method: "POST" });
      window.open(signed.url, "_blank", "noopener");
    });
  return (
    <Card>
      <CardContent>
        <Stack direction={{ xs: "column", sm: "row" }} spacing={2.5} sx={{ alignItems: { sm: "center" } }}>
          <FileThumbnail file={file.id} name={file.name} size={96} />
          <Stack sx={{ flex: 1, minInlineSize: 0 }}>
            <Typography variant="subtitle1" component="p" sx={{ overflowWrap: "anywhere" }}>
              {file.name}
            </Typography>
            <Typography variant="body2" color="text.secondary">
              {sizeText(file.size, language)}
            </Typography>
          </Stack>
          <Button variant="filled" icon="open_in_new" busy={busy} onClick={() => void open()}>
            {t("activity.file.open")}
          </Button>
        </Stack>
      </CardContent>
    </Card>
  );
}
