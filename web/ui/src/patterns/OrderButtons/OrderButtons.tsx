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
 * Moves something of a list one place up or down, beside dragging it, so the keyboard and a touch screen do it too. The
 * arrow that leads nowhere is disabled, never hidden.
 */

import IconButton from "@mui/material/IconButton";
import Stack from "@mui/material/Stack";
import Tooltip from "@mui/material/Tooltip";

import { Icon } from "../../components/Icon";

/** The props of `OrderButtons`. */
export interface OrderButtonsProps {
  /** Its place in the list, from 0, and how many the list holds. */
  readonly index: number;
  readonly count: number;
  /** Moves it one place: -1 up, 1 down. */
  readonly onMove: (by: -1 | 1) => void;
  /** Whether a move is running. */
  readonly disabled?: boolean;
  /** What the arrows say. */
  readonly labels: { readonly up: string; readonly down: string };
  /** What the arrows are called, naming what they move, such as "Move Physics up"; what they say when not given. */
  readonly names?: { readonly up: string; readonly down: string };
}

/** `<OrderButtons index={0} count={3} onMove={(by) => move(0, by)} labels={{ up: "Up", down: "Down" }} />` */
export function OrderButtons({ index, count, onMove, disabled = false, labels, names = labels }: OrderButtonsProps) {
  const arrow = (way: "up" | "down", stuck: boolean) => (
    <Tooltip title={labels[way]}>
      <span>
        <IconButton size="small" aria-label={names[way]} disabled={disabled || stuck} onClick={() => onMove(way === "up" ? -1 : 1)}>
          <Icon name={way === "up" ? "arrow_upward" : "arrow_downward"} size="small" />
        </IconButton>
      </span>
    </Tooltip>
  );
  return (
    <Stack direction="row" component="span">
      {arrow("up", index === 0)}
      {arrow("down", index >= count - 1)}
    </Stack>
  );
}

/** `moved(["a", "b", "c"], 0, 1)`: a list with one of its items some places further. */
export function moved<T>(list: readonly T[], index: number, by: number): T[] {
  const next = [...list];
  const to = index + by;
  if (index < 0 || index >= next.length || to < 0 || to >= next.length) return next;
  next.splice(to, 0, ...next.splice(index, 1));
  return next;
}
