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

/** What a message was before each change, for whoever keeps the forum in order: the latest first, each with who left it so. */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, Loading } from "@kampus/ui";
import { browserApi, Failure, RichText, useAction, useI18n, useRead } from "@kampus/web/host/client";
import { listAddress } from "@kampus/web/host/lists";

import type { Versions } from "./forum";

/** How many versions are read at once. */
const AT_ONCE = 20;

/** `<VersionsDialog message={id} onClose={close} />` */
export function VersionsDialog({ message, onClose }: { readonly message: string; readonly onClose: () => void }) {
  const { t, date } = useI18n();
  const address = listAddress(`/activity_forum/messages/${message}/versions`, {});
  const { data, failure, again } = useRead<Versions>(address(AT_ONCE));
  const [more, setMore] = useState<readonly Versions[]>([]);
  const { busy, run } = useAction();
  const pages = data ? [data, ...more] : [];
  const next = pages.at(-1)?.next;
  return (
    <Dialog open onClose={onClose} fullWidth maxWidth="sm" aria-labelledby="versions-title">
      <DialogTitle id="versions-title">{t("activity_forum.versions.title")}</DialogTitle>
      <DialogContent dividers>
        {failure ? <Failure error={failure as Error} onRetry={again} /> : null}
        {!data && !failure ? <Loading label={t("activity_forum.reading")} /> : null}
        <Stack component="ol" spacing={3} sx={{ listStyle: "none", m: 0, p: 0 }}>
          {pages
            .flatMap((page) => page.items)
            .map((one) => (
              <li key={one.written_at}>
                <Typography variant="caption" color="text.secondary" component="p" suppressHydrationWarning>
                  {t("activity_forum.row.by", { name: one.author?.name ?? t("activity_forum.nobody"), when: date(one.written_at) })}
                </Typography>
                {one.title ? <Typography sx={{ fontWeight: 700, overflowWrap: "anywhere" }}>{one.title}</Typography> : null}
                <RichText html={one.body} sx={{ overflowWrap: "anywhere" }} />
                {one.files.length ? (
                  <Typography variant="body2" color="text.secondary" sx={{ overflowWrap: "anywhere" }}>
                    {t("activity_forum.versions.files", { names: one.files.join(", ") })}
                  </Typography>
                ) : null}
              </li>
            ))}
        </Stack>
      </DialogContent>
      <DialogActions>
        {next ? (
          <Button variant="outlined" busy={busy} onClick={() => void run(async () => setMore([...more, await browserApi<Versions>(address(AT_ONCE, next))]))}>
            {t("activity_forum.more")}
          </Button>
        ) : null}
        <Button variant="text" onClick={onClose}>
          {t("activity_forum.shut")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
