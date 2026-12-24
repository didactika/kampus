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

/** The choice of appearance: light, dark or like the device, kept in the browser of the person. */

import IconButton from "@mui/material/IconButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Tooltip from "@mui/material/Tooltip";
import { useColorScheme } from "@mui/material/styles";
import { useId, useState } from "react";

import { Icon } from "@kampus/ui";

import { useI18n } from "../i18n/I18nProvider";

/** The modes, with their icon. */
const MODES = [
  ["light", "light_mode"],
  ["dark", "dark_mode"],
  ["system", "brightness_auto"],
] as const;

/** A button that opens the choice of appearance. */
export function SchemeMenu() {
  const { t, language } = useI18n();
  const { mode, setMode } = useColorScheme();
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const menu = useId();
  const current = MODES.find(([name]) => name === mode) ?? MODES[2];
  return (
    <>
      <Tooltip title={t("scheme.label")}>
        <IconButton
          color="inherit"
          aria-label={t("scheme.label")}
          aria-haspopup="menu"
          aria-controls={anchor ? menu : undefined}
          aria-expanded={anchor ? true : undefined}
          onClick={(event) => setAnchor(event.currentTarget)}
        >
          <Icon name={current[1]} />
        </IconButton>
      </Tooltip>
      <Menu id={menu} lang={language} anchorEl={anchor} open={Boolean(anchor)} onClose={() => setAnchor(null)}>
        {MODES.map(([name, icon]) => (
          <MenuItem
            key={name}
            selected={name === mode}
            onClick={() => {
              setMode(name);
              setAnchor(null);
            }}
          >
            <ListItemIcon>
              <Icon name={icon} size="small" />
            </ListItemIcon>
            {t(`scheme.${name}`)}
          </MenuItem>
        ))}
      </Menu>
    </>
  );
}
