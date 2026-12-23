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

/** One thing a calendar shows, as a button that opens it: the colour of its calendar, its time and its title. */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Typography from "@mui/material/Typography";

import type { CalendarItem } from "./types";

/** The props of `ItemButton`. */
export interface ItemButtonProps {
  readonly item: CalendarItem;
  /** The colour of its calendar, as a path of the palette. */
  readonly colour: string;
  /** Its time, told in the language of the page; none for something that lasts whole days. */
  readonly time: string | null;
  /** What a screen reader hears: its time, its title and its calendar. */
  readonly label: string;
  /** How it is laid out: cut to one line, as in a grid; its time above its title, as in a column; or beside it, as in a list. */
  readonly shape?: "line" | "stacked" | "row";
  readonly onOpen: (item: CalendarItem) => void;
}

/** `<ItemButton item={item} colour="primary.main" time="9:00" label="…" onOpen={open} />` */
export function ItemButton({ item, colour, time, label, shape = "line", onOpen }: ItemButtonProps) {
  return (
    <ButtonBase
      onClick={() => onOpen(item)}
      aria-label={label}
      sx={{
        display: "flex",
        flexDirection: shape === "stacked" ? "column" : "row",
        alignItems: shape === "stacked" ? "stretch" : "baseline",
        justifyContent: "flex-start",
        gap: shape === "stacked" ? 0 : 0.75,
        inlineSize: "100%",
        minInlineSize: 0,
        px: 0.75,
        py: 0.25,
        borderRadius: "var(--k-shape-small)",
        textAlign: "start",
        borderInlineStart: 3,
        borderColor: colour,
        bgcolor: "action.hover",
        "&:hover": { bgcolor: "action.selected" },
        "&.Mui-focusVisible": { outline: 2, outlineColor: "primary.main", outlineOffset: 1 },
      }}
    >
      {time ? (
        <Typography component="span" variant="caption" color="text.secondary" sx={{ flexShrink: 0, fontVariantNumeric: "tabular-nums" }}>
          {time}
        </Typography>
      ) : null}
      <Box component="span" sx={{ typography: "body2", minInlineSize: 0, ...(shape !== "line" ? { overflowWrap: "break-word" } : { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }) }}>
        {item.title}
      </Box>
    </ButtonBase>
  );
}
