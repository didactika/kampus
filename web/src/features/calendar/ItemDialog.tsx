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
 * One thing of a calendar told whole: what it is, when, and in which calendar, with where it leads and, for whoever
 * may change it, what may be done with it.
 */

import Dialog from "@mui/material/Dialog";
import DialogActions from "@mui/material/DialogActions";
import DialogContent from "@mui/material/DialogContent";
import DialogTitle from "@mui/material/DialogTitle";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { Button, Icon, StatusBadge } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import type { CalendarItem } from "./types";

/** The props of `ItemDialog`. */
export interface ItemDialogProps {
  /** The item; none when closed. */
  readonly item: CalendarItem | null;
  /** When it happens, told in the language of the page. */
  readonly when: string;
  /** The name of its calendar. */
  readonly calendar: string;
  /** Where it leads: the course of the date of an activity. */
  readonly href: string | null;
  /** Whether the person may change it. */
  readonly changes: boolean;
  readonly busy: boolean;
  /** Changes the entry as a whole. */
  readonly onChange: (item: CalendarItem) => void;
  /** Changes this occurrence alone. */
  readonly onChangeOccurrence: (item: CalendarItem) => void;
  /** Leaves this occurrence out. */
  readonly onCancelOccurrence: (item: CalendarItem) => void;
  /** Puts this occurrence back as its rule has it. */
  readonly onRestoreOccurrence: (item: CalendarItem) => void;
  /** Deletes the entry. */
  readonly onDelete: (item: CalendarItem) => void;
  readonly onClose: () => void;
}

/** `<ItemDialog item={item} when="…" calendar="…" href={null} changes busy={false} … />` */
export function ItemDialog({ item, when, calendar, href, changes, busy, onChange, onChangeOccurrence, onCancelOccurrence, onRestoreOccurrence, onDelete, onClose }: ItemDialogProps) {
  const { t } = useI18n();
  const repeats = Boolean(item?.occurrence);
  const moved = Boolean(item?.occurrence && item.occurrence !== item.starts_at);
  return (
    <Dialog open={item !== null} onClose={() => !busy && onClose()} fullWidth maxWidth="xs">
      {item ? (
        <>
          <DialogTitle sx={{ overflowWrap: "anywhere" }}>{item.title}</DialogTitle>
          <DialogContent>
            <Stack spacing={1.5}>
              <Stack direction="row" spacing={1} sx={{ alignItems: "center", flexWrap: "wrap", rowGap: 0.5 }}>
                <StatusBadge label={t(`calendar.${item.kind}`)} tone={item.kind === "entry" ? "primary" : item.kind === "imported" ? "neutral" : "info"} />
                {repeats ? <StatusBadge label={t("calendar.repeats")} tone="neutral" /> : null}
              </Stack>
              <Stack direction="row" spacing={1} sx={{ alignItems: "flex-start" }}>
                <Icon name="schedule" size="small" />
                <Typography>{when}</Typography>
              </Stack>
              <Stack direction="row" spacing={1} sx={{ alignItems: "flex-start" }}>
                <Icon name="calendar_month" size="small" />
                <Typography sx={{ overflowWrap: "anywhere" }}>{calendar}</Typography>
              </Stack>
              {href ? (
                <div>
                  <Button component={Link} href={href} variant="text" icon="school">
                    {t("calendar.open.course")}
                  </Button>
                </div>
              ) : null}
              {changes && repeats ? (
                <Stack spacing={0.5} sx={{ alignItems: "flex-start" }}>
                  <Typography variant="subtitle2" component="h3">
                    {t("calendar.occurrence.this")}
                  </Typography>
                  <Button variant="text" icon="edit" disabled={busy} onClick={() => onChangeOccurrence(item)}>
                    {t("calendar.occurrence.change")}
                  </Button>
                  {moved ? (
                    <Button variant="text" icon="undo" disabled={busy} onClick={() => onRestoreOccurrence(item)}>
                      {t("calendar.occurrence.restore")}
                    </Button>
                  ) : null}
                  <Button variant="text" tone="danger" icon="event_busy" disabled={busy} onClick={() => onCancelOccurrence(item)}>
                    {t("calendar.occurrence.cancel")}
                  </Button>
                </Stack>
              ) : null}
              {changes ? (
                <Stack spacing={0.5} sx={{ alignItems: "flex-start" }}>
                  {repeats ? (
                    <Typography variant="subtitle2" component="h3">
                      {t("calendar.occurrence.every")}
                    </Typography>
                  ) : null}
                  <Button variant="text" icon="edit" disabled={busy} onClick={() => onChange(item)}>
                    {repeats ? t("calendar.entry.change.all") : t("calendar.entry.change")}
                  </Button>
                  <Button variant="text" tone="danger" icon="delete" disabled={busy} onClick={() => onDelete(item)}>
                    {repeats ? t("calendar.entry.delete.all") : t("calendar.entry.delete")}
                  </Button>
                </Stack>
              ) : null}
            </Stack>
          </DialogContent>
          <DialogActions>
            <Button variant="text" onClick={onClose}>
              {t("calendar.close")}
            </Button>
          </DialogActions>
        </>
      ) : null}
    </Dialog>
  );
}
