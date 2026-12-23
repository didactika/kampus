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
 * What may be done with the rows chosen in a list: it shows only while some are, above the list, with how many they
 * are, the actions they take together and a way to let them go.
 */

import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import type { ReactNode } from "react";

import { Button } from "../../components/Button";

/** The props of `SelectionBar`. */
export interface SelectionBarProps {
  /** How many rows are chosen; the bar shows only when some are. */
  readonly count: number;
  /** What the bar is, for assistive technology. */
  readonly label: string;
  /** How many are chosen, in words. */
  readonly message: string;
  readonly clearLabel: string;
  readonly onClear: () => void;
  /** The actions. */
  readonly children: ReactNode;
}

/** `<SelectionBar count={2} label="Actions" message="2 chosen" clearLabel="Clear" onClear={clear}>…</SelectionBar>` */
export function SelectionBar({ count, label, message, clearLabel, onClear, children }: SelectionBarProps) {
  if (count === 0) return null;
  return (
    <Stack
      direction="row"
      role="toolbar"
      aria-label={label}
      sx={{ alignItems: "center", flexWrap: "wrap", gap: 1, px: 2, py: 1, borderRadius: "var(--k-shape-large)", bgcolor: "color-mix(in srgb, var(--k-palette-primary-main) 8%, transparent)" }}
    >
      <Typography variant="body2" aria-live="polite" sx={{ fontWeight: 600, mr: 1 }}>
        {message}
      </Typography>
      {children}
      <Box sx={{ flex: 1 }} />
      <Button variant="text" onClick={onClear}>
        {clearLabel}
      </Button>
    </Stack>
  );
}
