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
 * A month as whole weeks: a column per day of the week and a cell per day with what happens in it, the first of them
 * shown and the rest counted, or only counted where there is no room; a day opens its week.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Link from "@mui/material/Link";
import type { ReactNode } from "react";

import { dayKey } from "./dates";
import type { CalendarItem } from "./types";

/** How many items a day shows before the rest are counted. */
const SHOWN = 3;

/** The props of `MonthGrid`. */
export interface MonthGridProps {
  /** The days shown, whole weeks from the day weeks start on. */
  readonly days: readonly Date[];
  /** The month the grid is of, from 0. */
  readonly month: number;
  /** Today, as the key of its day. */
  readonly today: string;
  /** What happens on each day, by the key of the day. */
  readonly items: ReadonlyMap<string, readonly CalendarItem[]>;
  /** The name of a day of the week, short and whole. */
  readonly weekday: (day: Date) => { readonly short: string; readonly long: string };
  /** A day told whole, for a screen reader. */
  readonly dayLabel: (day: Date) => string;
  /** How many things a day holds, told for a screen reader. */
  readonly count: (count: number) => string;
  /** How the items left out of a day are told. */
  readonly more: (count: number) => string;
  /** One item. */
  readonly render: (item: CalendarItem) => ReactNode;
  /** Opens a day. */
  readonly onDay: (day: Date) => void;
}

/** `<MonthGrid days={days} month={0} today="2030-01-15" items={byDay} … />` */
export function MonthGrid({ days, month, today, items, weekday, dayLabel, count, more, render, onDay }: MonthGridProps) {
  const weeks = Array.from({ length: days.length / 7 }, (_, week) => days.slice(week * 7, week * 7 + 7));
  return (
    <Box component="table" sx={{ inlineSize: "100%", tableLayout: "fixed", borderCollapse: "collapse" }}>
      <thead>
        <tr>
          {days.slice(0, 7).map((day) => {
            const name = weekday(day);
            return (
              <Box component="th" scope="col" key={day.getDay()} abbr={name.long} sx={{ py: 1, typography: "caption", color: "text.secondary", fontWeight: 600, textAlign: "start", px: 0.75 }}>
                {name.short}
              </Box>
            );
          })}
        </tr>
      </thead>
      <tbody>
        {weeks.map((week) => (
          <tr key={dayKey(week[0] ?? new Date(0))}>
            {week.map((day) => {
              const key = dayKey(day);
              const here = items.get(key) ?? [];
              const outside = day.getMonth() !== month;
              return (
                <Box component="td" key={key} sx={{ verticalAlign: "top", overflow: "hidden", border: 1, borderColor: "divider", p: 0.5, blockSize: { xs: 64, md: 124 }, bgcolor: outside ? "action.hover" : "background.paper" }}>
                  <ButtonBase
                    onClick={() => onDay(day)}
                    aria-label={here.length ? `${dayLabel(day)}, ${count(here.length)}` : dayLabel(day)}
                    aria-current={key === today ? "date" : undefined}
                    sx={{
                      minInlineSize: 28,
                      blockSize: 28,
                      px: 0.75,
                      mb: 0.25,
                      borderRadius: "var(--k-shape-full)",
                      typography: "body2",
                      fontWeight: key === today ? 700 : 400,
                      color: key === today ? "primary.contrastText" : outside ? "text.secondary" : "text.primary",
                      bgcolor: key === today ? "primary.main" : "transparent",
                      "&:hover": { bgcolor: key === today ? "primary.dark" : "action.selected" },
                      "&.Mui-focusVisible": { outline: 2, outlineColor: "primary.main", outlineOffset: 1 },
                    }}
                  >
                    {day.getDate()}
                  </ButtonBase>
                  {here.length ? (
                    <Box aria-hidden sx={{ display: { xs: "flex", md: "none" }, alignItems: "center", gap: 0.5, px: 0.75, typography: "caption", color: "text.secondary" }}>
                      <Box component="span" sx={{ inlineSize: 8, blockSize: 8, borderRadius: "50%", bgcolor: "primary.main" }} />
                      {here.length}
                    </Box>
                  ) : null}
                  <Box component="ul" sx={{ listStyle: "none", m: 0, p: 0, display: { xs: "none", md: "grid" }, gridTemplateColumns: "minmax(0, 1fr)", gap: 0.25 }}>
                    {here.slice(0, SHOWN).map((item, index) => (
                      <li key={index}>{render(item)}</li>
                    ))}
                  </Box>
                  {here.length > SHOWN ? (
                    <Link component="button" type="button" variant="caption" underline="hover" onClick={() => onDay(day)} sx={{ px: 0.75, display: { xs: "none", md: "inline" } }}>
                      {more(here.length - SHOWN)}
                    </Link>
                  ) : null}
                </Box>
              );
            })}
          </tr>
        ))}
      </tbody>
    </Box>
  );
}
