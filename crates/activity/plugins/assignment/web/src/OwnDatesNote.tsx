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
// @package   kampus-activity-assignment
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The dates somebody has of their own in an assignment, under where their work stands; nothing without any. */

import Typography from "@mui/material/Typography";

import { useI18n } from "@kampus/web/host/client";

import type { OwnDates } from "./assignment";

/** `<OwnDatesNote own={one.own_dates} reason />`: with `reason`, also why, for whoever may read it. */
export function OwnDatesNote({ own, reason = false }: { readonly own: OwnDates | null | undefined; readonly reason?: boolean }) {
  const { t, date } = useI18n();
  if (!own) return null;
  const told = () => {
    if (own.closed) return t("activity_assignment.own.closed");
    if (own.due_at && own.cutoff_at) return t("activity_assignment.own.both", { due: date(own.due_at), until: date(own.cutoff_at) });
    return own.due_at ? t("activity_assignment.own.due", { date: date(own.due_at) }) : t("activity_assignment.own.until", { date: date(own.cutoff_at ?? "") });
  };
  return (
    <Typography variant="caption" color="text.secondary" component="p" suppressHydrationWarning sx={{ mt: 0.5 }}>
      {[told(), reason && own.reason ? t("activity_assignment.own.reason", { reason: own.reason }) : ""].filter(Boolean).join(" · ")}
    </Typography>
  );
}
