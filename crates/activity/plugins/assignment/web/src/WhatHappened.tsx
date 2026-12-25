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

/** What happened to a piece of work, the last first: who did it, when, the grade there was and what was said. */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";

import { SectionCard } from "@kampus/ui";
import { useI18n } from "@kampus/web/host/client";

import type { Reviewing } from "./assignment";

/** `<WhatHappened history={reviewing.history} />` */
export function WhatHappened({ history }: Pick<Reviewing, "history">) {
  const { t, date, number } = useI18n();
  return (
    <SectionCard dense icon="history" title={t("activity_assignment.history")}>
      <Box component="ol" sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 1.5, maxBlockSize: 320, overflowY: "auto" }}>
        {history.map((one, at) => (
          <Box component="li" key={at}>
            <Typography variant="body2">
              {t(`activity_assignment.history.${one.what}`)}
              {one.grade_after ? ` · ${one.grade_before && one.grade_before !== one.grade_after ? t("activity_assignment.history.from", { before: number(one.grade_before), after: number(one.grade_after) }) : number(one.grade_after)}` : ""}
            </Typography>
            {one.note ? (
              <Typography variant="body2" sx={{ overflowWrap: "anywhere", fontStyle: "italic" }}>
                {one.note}
              </Typography>
            ) : null}
            <Typography variant="caption" color="text.secondary" suppressHydrationWarning>
              {[one.by?.name, date(one.at)].filter(Boolean).join(" · ")}
            </Typography>
          </Box>
        ))}
      </Box>
    </SectionCard>
  );
}
