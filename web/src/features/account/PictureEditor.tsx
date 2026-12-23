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
 * The picture of the person in their profile: shown, or their initials; a new one is chosen, framed and sent, and the
 * one they have is taken away.
 */

import Avatar from "@mui/material/Avatar";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRef, useState } from "react";

import { Button, SectionCard } from "@kampus/ui";

import { browserApi } from "../../api/browser";
import { useI18n } from "../../i18n/I18nProvider";
import { PictureCrop } from "../files/PictureCrop";
import { uploadFile, uploadWords } from "../files/upload";
import { useAccountPicture } from "../files/useAccountPicture";
import { useAction } from "../shell/useAction";

/** The area of profile pictures. */
const AREA = "users.picture";

/** `<PictureEditor account={id} campus={campus} initials="AL" />` */
export function PictureEditor({ account, campus, initials }: { readonly account: string; readonly campus: string; readonly initials: string }) {
  const { t, language } = useI18n();
  const input = useRef<HTMLInputElement>(null);
  const { url, again } = useAccountPicture(account);
  const [chosen, setChosen] = useState<File | null>(null);
  const { busy, run } = useAction();

  const send = (picture: Blob) =>
    run(
      async () => {
        const file = await uploadFile(picture, { area: AREA, scope: campus }, () => undefined, "picture.png").done;
        await browserApi("/users/me/picture", { method: "PUT", body: { file: file.id } });
        setChosen(null);
        again();
      },
      { done: t("files.picture.saved"), words: { ...uploadWords(t, language), "files.too_large": t("files.picture.too_large") }, otherwise: t("files.failed") },
    );

  const remove = () =>
    run(
      async () => {
        await browserApi("/users/me/picture", { method: "DELETE" });
        again();
      },
      { done: t("files.picture.removed") },
    );

  return (
    <SectionCard title={t("files.picture.title")}>
      <Stack direction={{ xs: "column", sm: "row" }} spacing={2.5} sx={{ alignItems: { sm: "center" } }}>
        <Avatar src={url ?? undefined} alt={url ? t("files.picture.yours") : undefined} sx={{ inlineSize: 88, blockSize: 88, fontSize: "2rem", fontWeight: 700, backgroundImage: url ? undefined : "var(--k-palette-gradient-primary)", color: "primary.contrastText" }}>
          {initials}
        </Avatar>
        <Stack spacing={1}>
          <Typography variant="body2" color="text.secondary">
            {t("files.picture.lead")}
          </Typography>
          <Stack direction="row" spacing={1}>
            <Button variant="outlined" icon="photo_camera" busy={busy} onClick={() => input.current?.click()}>
              {url ? t("files.picture.change") : t("files.picture.add")}
            </Button>
            {url ? (
              <Button variant="text" tone="danger" icon="delete" busy={busy} onClick={() => void remove()}>
                {t("files.picture.remove")}
              </Button>
            ) : null}
          </Stack>
          <input
            ref={input}
            hidden
            type="file"
            accept="image/png,image/jpeg,image/gif,image/webp"
            aria-label={t("files.picture.add")}
            onChange={(event) => {
              setChosen(event.target.files?.[0] ?? null);
              event.target.value = "";
            }}
          />
        </Stack>
      </Stack>
      <PictureCrop file={chosen} busy={busy} onCancel={() => setChosen(null)} onCrop={(picture) => void send(picture)} />
    </SectionCard>
  );
}
