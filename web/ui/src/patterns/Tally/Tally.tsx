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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------


"use client";

/**
 * How much of a whole something has, as a thin bar with its number written beside it: how many people chose an option
 * or gave an answer. Several of them, one under another, are compared at a glance, since all start and end together.
 */

import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";

/** The props of `Tally`. */
export interface TallyProps {
  /** How many it has. */
  readonly value: number;
  /** Of how many. */
  readonly total: number;
  /** What it counts, for assistive technology. */
  readonly label: string;
  /** Its number in words, such as `12 · 40 %`: what the bar tells, for whoever reads it. */
  readonly text: string;
}

/** `<Tally value={12} total={30} label="Monday" text="12 · 40 %" />` */
export function Tally({ value, total, label, text }: TallyProps) {
  const share = total > 0 ? Math.min(100, Math.max(0, (value / total) * 100)) : 0;
  return (
    <Stack component="span" direction="row" spacing={1.5} sx={{ alignItems: "center", inlineSize: "100%" }}>
      <LinearProgress variant="determinate" value={share} aria-label={label} aria-valuetext={text} sx={{ display: "block", flex: 1, minInlineSize: 0, blockSize: 8 }} />
      <Typography component="span" variant="caption" color="text.secondary" aria-hidden sx={{ flex: "none", minInlineSize: "12ch", textAlign: "end", fontVariantNumeric: "tabular-nums" }}>
        {text}
      </Typography>
    </Stack>
  );
}
