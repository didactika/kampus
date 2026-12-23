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
 * Days told one after another with what happens in each: the seven days of a week side by side, or the days of an
 * agenda that hold something, one under another.
 */

import Box from "@mui/material/Box";
import Typography from "@mui/material/Typography";
import type { ReactNode } from "react";

import { dayKey } from "./dates";
import type { CalendarItem } from "./types";

/** The props of `DayList`. */
export interface DayListProps {
  /** The days told. */
  readonly days: readonly Date[];
  /** Whether the days sit side by side, as a week, or one under another leaving out the empty ones, as an agenda. */
  readonly columns: boolean;
  /** Today, as the key of its day. */
  readonly today: string;
  /** What happens on each day, by the key of the day. */
  readonly items: ReadonlyMap<string, readonly CalendarItem[]>;
  /** A day told whole. */
  readonly dayLabel: (day: Date) => string;
  /** What a day with nothing says, in a week. */
  readonly nothing: string;
  /** One item. */
  readonly render: (item: CalendarItem) => ReactNode;
  /** Adds an entry on a day; none for whoever may add nowhere. */
  readonly add?: (day: Date) => ReactNode;
}

/** `<DayList days={days} columns today="2030-01-15" items={byDay} … />` */
export function DayList({ days, columns, today, items, dayLabel, nothing, render, add }: DayListProps) {
  const told = columns ? days : days.filter((day) => (items.get(dayKey(day)) ?? []).length > 0);
  return (
    <Box component="ol" sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: columns ? 1 : 2, gridTemplateColumns: columns ? { xs: "1fr", md: "repeat(7, minmax(0, 1fr))" } : "1fr" }}>
      {told.map((day) => {
        const key = dayKey(day);
        const here = items.get(key) ?? [];
        return (
          <Box component="li" key={key} sx={{ minInlineSize: 0, border: columns ? 1 : 0, borderColor: key === today ? "primary.main" : "divider", borderRadius: "var(--k-shape-borderRadius)", p: columns ? 1 : 0, minBlockSize: columns ? { md: 220 } : undefined }}>
            <Box sx={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 1, mb: 0.75 }}>
              <Typography component="h3" variant="subtitle2" color={key === today ? "primary.main" : "text.primary"} aria-current={key === today ? "date" : undefined}>
                {dayLabel(day)}
              </Typography>
              {add ? add(day) : null}
            </Box>
            {here.length ? (
              <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0, display: "grid", gap: 0.5 }}>
                {here.map((item, index) => (
                  <li key={index}>{render(item)}</li>
                ))}
              </Box>
            ) : (
              <Typography variant="caption" color="text.secondary">
                {nothing}
              </Typography>
            )}
          </Box>
        );
      })}
    </Box>
  );
}
