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

/**
 * Bringing a package to the campus: dropped or chosen, it is checked and nothing of it runs; what follows is the page
 * of the plugin, which says what it asks for before anybody grants it. A package that is refused says why, with what
 * whoever makes it needs to correct it.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRouter } from "next/navigation";
import { useState } from "react";

import { Button } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { explain } from "../../../api/explain";
import { ApiError } from "../../../api/problem";
import type { PluginDetail } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import { textOr, type Translate } from "../../../i18n/translator";
import { DropZone } from "../../files/DropZone";
import { useViewing } from "../../view-as/Viewing";
import { PACKAGE, pluginHref } from "./words";

/** Why a package was refused, and what of it is wrong. */
interface Refusal {
  readonly why: string;
  /** What is wrong, as whoever makes the plugin reads it. */
  readonly detail: readonly string[];
}

/** `refusalOf(t, failure)`: why a package was not taken. */
export function refusalOf(t: Translate, failure: unknown): Refusal {
  if (!(failure instanceof ApiError)) return { why: explain(t, failure) ?? "", detail: [] };
  const key = `plugins.refused.${failure.code.replace("plugins.", "")}`;
  const words = textOr(t, key, "") && t(key, failure.params);
  const detail = [...failure.fields.map(({ field, rule }) => `${field}: ${rule}`), ...(failure.params["detail"] ? [failure.params["detail"]] : [])];
  return { why: words || explain(t, failure, { "413": t("plugins.refused.package_too_large") }) || "", detail };
}

interface InstallDialogProps {
  readonly open: boolean;
  readonly onClose: () => void;
  /** The package is a new version of a plugin that is already there. */
  readonly upgrade?: boolean;
}

/** `<InstallDialog open={open} onClose={close} upgrade />` */
export function InstallDialog({ open, onClose, upgrade = false }: InstallDialogProps) {
  const { t } = useI18n();
  const router = useRouter();
  const viewing = useViewing();
  const [busy, setBusy] = useState(false);
  const [refused, setRefused] = useState<Refusal | null>(null);

  const close = () => {
    setRefused(null);
    onClose();
  };
  const send = async ([file]: readonly File[]) => {
    setBusy(true);
    setRefused(null);
    try {
      const { component } = await browserApi<PluginDetail>("/plugins/packages", { method: "POST", body: file });
      close();
      router.push(pluginHref(component));
      // The page of the plugin may be the one that is open.
      router.refresh();
    } catch (failure) {
      setRefused(refusalOf(t, failure));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog open={open} onClose={busy ? undefined : close} fullWidth maxWidth="sm" aria-labelledby="install-plugin">
      <DialogTitle id="install-plugin">{t(upgrade ? "plugins.admin.upgrade" : "plugins.admin.install")}</DialogTitle>
      <DialogContent>
        <Stack spacing={2}>
          <Typography variant="body2" color="text.secondary">
            {t("plugins.admin.install.lead")}
          </Typography>
          <DropZone label={t("plugins.admin.install.package")} hint={t("plugins.admin.install.hint", { extension: PACKAGE })} accept={PACKAGE} busy={busy} disabled={viewing} onFiles={(files) => void send(files)} />
          {refused ? (
            <Alert severity="error">
              {refused.why}
              {refused.detail.length ? (
                <Box component="ul" aria-label={t("plugins.admin.install.wrong")} sx={{ m: 0, mt: 1, pl: 2.5, fontFamily: "monospace", fontSize: "0.8125rem", overflowWrap: "anywhere" }}>
                  {refused.detail.map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </Box>
              ) : null}
            </Alert>
          ) : null}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={close}>
          {t("action.cancel")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
