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
 * How a notification looks by mail, with the brand of the campus: its subject, and its page in a frame of its own
 * where nothing it holds can run or leave the frame.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Typography from "@mui/material/Typography";
import { useEffect, useState } from "react";

import { Button, Loading } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import type { MailPreview as Preview, NotificationTemplate } from "./types";

/** The props of `MailPreview`. */
export interface MailPreviewProps {
  readonly campus: string;
  /** What is shown: the words being written, or empty ones for those that would be sent now. */
  readonly template: NotificationTemplate;
  readonly onClose: () => void;
}

/** `<MailPreview campus={campus} template={draft} onClose={close} />` */
export function MailPreview({ campus, template, onClose }: MailPreviewProps) {
  const { t } = useI18n();
  const [shown, setShown] = useState<Preview | "failed" | null>(null);
  useEffect(() => {
    let current = true;
    browserApi<Preview>(`/notify/campuses/${campus}/templates/preview`, { method: "POST", body: template })
      .then((found) => current && setShown(found))
      .catch(() => current && setShown("failed"));
    return () => {
      current = false;
    };
  }, [campus, template]);
  return (
    <Dialog open onClose={onClose} fullWidth maxWidth="md">
      <DialogTitle>{t("admin.notifications.templates.preview")}</DialogTitle>
      <DialogContent>
        {shown === null ? (
          <Box sx={{ display: "grid", placeItems: "center", minBlockSize: 240 }}>
            <Loading label={t("loading")} />
          </Box>
        ) : shown === "failed" ? (
          <Alert severity="error">{t("error.generic")}</Alert>
        ) : (
          <>
            <Typography sx={{ mb: 1.5 }}>
              <strong>{t("admin.notifications.templates.subject")}:</strong> {shown.subject}
            </Typography>
            <Box component="iframe" title={t("admin.notifications.templates.preview")} sandbox="" srcDoc={shown.html} sx={{ inlineSize: "100%", blockSize: "min(60dvh, 560px)", border: 1, borderColor: "divider", borderRadius: 2, bgcolor: "common.white" }} />
          </>
        )}
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("calendar.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
