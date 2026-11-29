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
 * The calendars a person follows, each with its colour, shown or hidden: side by side while they are few, and in a
 * menu once they are many.
 */

import Box from "@mui/material/Box";
import Checkbox from "@mui/material/Checkbox";
import Chip from "@mui/material/Chip";
import Divider from "@mui/material/Divider";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Stack from "@mui/material/Stack";
import { useState } from "react";

import { Button } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";

/** How many calendars are told side by side before they go in a menu. */
const SIDE_BY_SIDE = 6;

/** The props of `CalendarFilter`. */
export interface CalendarFilterProps {
  /** The calendars, by key, in their order. */
  readonly keys: readonly string[];
  /** Those hidden. */
  readonly hidden: readonly string[];
  /** The name of a calendar. */
  readonly nameOf: (key: string) => string;
  /** The colour of a calendar, as a path of the palette. */
  readonly colourOf: (key: string) => string;
  readonly onChange: (hidden: readonly string[]) => void;
}

/** `<CalendarFilter keys={keys} hidden={hidden} nameOf={nameOf} colourOf={colourOf} onChange={setHidden} />` */
export function CalendarFilter({ keys, hidden, nameOf, colourOf, onChange }: CalendarFilterProps) {
  const { t } = useI18n();
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const toggle = (key: string) => onChange(hidden.includes(key) ? hidden.filter((k) => k !== key) : [...hidden, key]);
  const dot = (key: string, shown: boolean) => <Box component="span" aria-hidden sx={{ flexShrink: 0, inlineSize: 10, blockSize: 10, borderRadius: "50%", bgcolor: shown ? colourOf(key) : "transparent", border: 2, borderColor: colourOf(key) }} />;

  if (keys.length <= SIDE_BY_SIDE) {
    return (
      <Stack direction="row" spacing={1} role="group" aria-label={t("calendar.calendars")} sx={{ flexWrap: "wrap", rowGap: 1 }}>
        {keys.map((key) => {
          const shown = !hidden.includes(key);
          return <Chip key={key} size="small" variant={shown ? "filled" : "outlined"} label={nameOf(key)} aria-pressed={shown} onClick={() => toggle(key)} icon={<Box sx={{ display: "flex", ml: 1 }}>{dot(key, shown)}</Box>} sx={{ maxInlineSize: "100%" }} />;
        })}
      </Stack>
    );
  }
  const shown = keys.filter((key) => !hidden.includes(key)).length;
  return (
    <div>
      <Button variant="outlined" icon="calendar_month" aria-haspopup="menu" aria-expanded={anchor !== null} onClick={(event) => setAnchor(event.currentTarget)}>
        {t("calendar.calendars.shown", { shown, total: keys.length })}
      </Button>
      <Menu anchorEl={anchor} open={anchor !== null} onClose={() => setAnchor(null)} slotProps={{ paper: { sx: { maxBlockSize: 420, inlineSize: 340, maxInlineSize: "calc(100vw - 32px)" } }, list: { "aria-label": t("calendar.calendars") } }}>
        <MenuItem onClick={() => onChange([])} disabled={shown === keys.length}>
          {t("calendar.calendars.all")}
        </MenuItem>
        <MenuItem onClick={() => onChange([...keys])} disabled={shown === 0}>
          {t("calendar.calendars.none")}
        </MenuItem>
        <Divider />
        {keys.map((key) => {
          const on = !hidden.includes(key);
          return (
            <MenuItem key={key} role="menuitemcheckbox" aria-checked={on} dense onClick={() => toggle(key)}>
              <ListItemIcon sx={{ minInlineSize: 36 }}>
                <Checkbox edge="start" size="small" checked={on} tabIndex={-1} disableRipple slotProps={{ input: { "aria-hidden": true } }} sx={{ p: 0.5 }} />
              </ListItemIcon>
              {dot(key, true)}
              <ListItemText primary={nameOf(key)} sx={{ ml: 1 }} slotProps={{ primary: { noWrap: true } }} />
            </MenuItem>
          );
        })}
      </Menu>
    </div>
  );
}
