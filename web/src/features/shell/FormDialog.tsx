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
 * A form in a dialog, the same everywhere: its title, what it is for, its fields, and at its foot the way out and the
 * button that sends it. Enter sends it from any field of one line; while it runs it stays open and is not sent twice.
 * What it held shows until it has faded, so it never empties before the eyes of the person.
 */

import Box from "@mui/material/Box";
import Dialog, { type DialogProps } from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import { useRef, type FormEvent, type ReactNode } from "react";

import { Button } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** The props of `FormDialog`. */
export interface FormDialogProps {
  readonly open: boolean;
  readonly title: ReactNode;
  /** What it is for, over its fields. */
  readonly lead?: ReactNode;
  /** The text of the button that sends it, and its icon. */
  readonly submit: string;
  readonly icon?: string;
  /** Whether it is being sent. */
  readonly busy?: boolean;
  /** Whether what it holds may be sent. */
  readonly ready?: boolean;
  readonly onSubmit: (form: HTMLFormElement) => void;
  readonly onClose: () => void;
  /** Other actions, at the other end of its foot. */
  readonly actions?: ReactNode;
  readonly maxWidth?: DialogProps["maxWidth"];
  /** Its fields. */
  readonly children: ReactNode;
}

/** `<FormDialog open={open} title="New group" submit="Create" busy={busy} ready={name !== ""} onSubmit={create} onClose={close}>…</FormDialog>` */
export function FormDialog({ open, title, lead, submit, icon = "check", busy = false, ready = true, onSubmit, onClose, actions, maxWidth = "sm", children }: FormDialogProps) {
  const { t } = useI18n();
  const held = useRef({ title, lead, submit, children });
  if (open) held.current = { title, lead, submit, children };
  const shown = held.current;

  function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    // A dialog opened from a form is not part of it, though React tells the form of what happens in the dialog.
    event.stopPropagation();
    if (ready && !busy) onSubmit(event.currentTarget);
  }

  return (
    <Dialog open={open} onClose={busy ? undefined : onClose} fullWidth maxWidth={maxWidth}>
      <Box component="form" method="post" noValidate onSubmit={send} sx={{ display: "contents" }}>
        <DialogTitle sx={{ overflowWrap: "anywhere" }}>{shown.title}</DialogTitle>
        <DialogContent>
          <Stack spacing={2} sx={{ pt: 1 }}>
            {shown.lead ? (
              <Typography variant="body2" color="text.secondary">
                {shown.lead}
              </Typography>
            ) : null}
            {shown.children}
          </Stack>
        </DialogContent>
        <DialogActions>
          {actions ? (
            <>
              {actions}
              <Box sx={{ flex: 1 }} />
            </>
          ) : null}
          <Button variant="text" disabled={busy} onClick={onClose}>
            {t("action.cancel")}
          </Button>
          <Button type="submit" variant="filled" icon={icon} busy={busy} disabled={!ready}>
            {shown.submit}
          </Button>
        </DialogActions>
      </Box>
    </Dialog>
  );
}
