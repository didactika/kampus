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
 * Moves courses to another category, or a category under another (or to the top), chosen from the tree; each moves on
 * its own, last among its new siblings, and those that cannot move say so.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useState } from "react";

import { Button, useToast } from "@kampus/ui";

import { browserApi } from "../../../api/browser";
import { useI18n } from "../../../i18n/I18nProvider";
import { CategoryPicker, TOP } from "./CategoryPicker";

/** What is moved. */
export interface Moving {
  readonly kind: "course" | "category";
  readonly ids: readonly string[];
  /** Its name when it is one, for the title. */
  readonly name?: string;
}

/** `move(campus, { kind: "course", ids }, category)`: moves each; answers how many could not. */
export async function move(subject: Moving, to: string): Promise<number> {
  let failed = 0;
  for (const id of subject.ids) {
    try {
      if (subject.kind === "course") await browserApi(`/courses/courses/${id}/move`, { method: "POST", body: { category: to, place: { at: "last" } } });
      else await browserApi(`/courses/categories/${id}/move`, { method: "POST", body: { parent: to === TOP ? null : to, place: { at: "last" } } });
    } catch {
      failed += 1;
    }
  }
  return failed;
}

/** `<MoveDialog campus={campus} subject={moving} onClose={close} onDone={refresh} />` */
export function MoveDialog({ campus, subject, onClose, onDone }: { readonly campus: string; readonly subject: Moving | null; readonly onClose: () => void; readonly onDone: () => void }) {
  const { t } = useI18n();
  const toast = useToast();
  const [to, setTo] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function confirm() {
    if (!subject || to === null) return;
    setBusy(true);
    const failed = await move(subject, to);
    setBusy(false);
    toast(failed ? t("admin.courses.move.partial", { n: failed }) : t(`admin.courses.move.done.${subject.kind}`, { n: subject.ids.length }), failed ? "danger" : "success");
    setTo(null);
    onDone();
  }

  const title = subject ? (subject.name ? t("admin.courses.move.title.one", { name: subject.name }) : t(`admin.courses.move.title.${subject.kind}`, { n: subject.ids.length })) : "";
  return (
    <Dialog open={subject !== null} onClose={() => !busy && onClose()} fullWidth maxWidth="sm">
      <DialogTitle>{title}</DialogTitle>
      <DialogContent>
        <Stack spacing={1.5} sx={{ pt: 1 }}>
          <Typography variant="body2" color="text.secondary">
            {subject?.kind === "category" ? t("admin.courses.move.lead.category") : t("admin.courses.move.lead.course")}
          </Typography>
          {subject ? <CategoryPicker campus={campus} value={to} onChange={setTo} top={subject.kind === "category"} excluded={subject.kind === "category" ? subject.ids : []} /> : null}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button variant="text" disabled={busy} onClick={onClose}>
          {t("changes.discard")}
        </Button>
        <Button variant="filled" icon="drive_file_move" busy={busy} disabled={to === null} onClick={() => void confirm()}>
          {t("admin.courses.move.do")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
