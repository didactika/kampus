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

import Box from "@mui/material/Box";
import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Typography from "@mui/material/Typography";

import { Button, Loading } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import type { Translate } from "../../../i18n/translator";
import { Failure } from "../../shell/Failure";
import { useRead } from "../../shell/useRead";
import type { MailPreview as Preview, NotificationTemplate } from "./types";

/** The props of `MailPreview`. */
export interface MailPreviewProps {
  readonly campus: string;
  /** What is shown: the words being written, or empty ones for those that would be sent now. */
  readonly template: NotificationTemplate;
  readonly onClose: () => void;
}

/** What a preview shows in the place of what changes from one notification to another. */
const EXAMPLES = ["about", "by", "course_name", "link", "people", "reason"] as const;

/** The examples in the language of the reader. */
const examplesOf = (t: Translate) => Object.fromEntries(EXAMPLES.map((name) => [name, t(`admin.notifications.templates.example.${name}`)]));

/** `<MailPreview campus={campus} template={draft} onClose={close} />` */
export function MailPreview({ campus, template, onClose }: MailPreviewProps) {
  const { t } = useI18n();
  const { data: shown, failure, again } = useRead(`/notify/campuses/${campus}/templates/preview`, (address) => browserApi<Preview>(address, { method: "POST", body: { ...template, examples: examplesOf(t) } }));
  return (
    <Dialog open onClose={onClose} fullWidth maxWidth="md">
      <DialogTitle>{t("admin.notifications.templates.preview")}</DialogTitle>
      <DialogContent>
        {failure ? (
          <Failure error={failure as Error} onRetry={again} />
        ) : !shown ? (
          <Box sx={{ display: "grid", placeItems: "center", minBlockSize: 240 }}>
            <Loading label={t("loading")} />
          </Box>
        ) : (
          <>
            <Typography sx={{ mb: 1.5 }}>
              <strong>{t("admin.notifications.templates.subject")}:</strong> {shown.subject}
            </Typography>
            <Box component="iframe" title={t("admin.notifications.templates.preview")} sandbox="" srcDoc={shown.html} sx={{ inlineSize: "100%", blockSize: "min(60dvh, 560px)", border: 1, borderColor: "divider", borderRadius: "var(--k-shape-borderRadius)", bgcolor: "common.white" }} />
          </>
        )}
      </DialogContent>
      <DialogActions>
        <Button variant="text" onClick={onClose}>
          {t("action.close")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
