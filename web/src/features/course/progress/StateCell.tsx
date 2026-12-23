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
 * The state of a person on a course module in the progress report: an icon told in words, marked when a teacher
 * decided it, with a menu to decide another state or to remove the decision.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Divider from "@mui/material/Divider";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Tooltip from "@mui/material/Tooltip";
import { useState } from "react";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { STATES, type StateCode, type StateView } from "./types";

/** How each state looks: its icon and its colour. */
export const LOOKS: Readonly<Record<StateCode, { readonly icon: string; readonly color: string }>> = {
  not_started: { icon: "radio_button_unchecked", color: "text.secondary" },
  in_progress: { icon: "clock_loader_40", color: "info.main" },
  done: { icon: "check_circle", color: "success.main" },
  done_passed: { icon: "verified", color: "success.main" },
  done_failed: { icon: "cancel", color: "error.main" },
};

/** The props of `StateCell`. */
export interface StateCellProps {
  readonly state: StateView | undefined;
  /** The person and the course module, to tell the cell. */
  readonly name: string;
  readonly module: string;
  /** Whether the person may decide states here. */
  readonly decides: boolean;
  readonly onDecide: (state: StateCode) => void;
  readonly onClear: () => void;
}

/** `<StateCell state={found} name="Ada" module="Read me" decides onDecide={…} onClear={…} />` */
export function StateCell({ state, name, module, decides, onDecide, onClear }: StateCellProps) {
  const { t, relative } = useI18n();
  const [menu, setMenu] = useState<HTMLElement | null>(null);
  const code = state?.state ?? "not_started";
  const decided = state?.source === "exception";
  const look = LOOKS[code];
  const told = t("tracking.cell", { name, module, state: t(`state.${code}`) }) + (decided ? ` · ${t("tracking.decided")}` : "");
  const mark = (
    <Box sx={{ position: "relative", display: "inline-flex", color: look.color }}>
      <Icon name={look.icon} size="small" />
      {decided ? <Box component="span" sx={{ position: "absolute", insetBlockStart: -2, insetInlineEnd: -3, inlineSize: 7, blockSize: 7, borderRadius: "50%", bgcolor: "warning.main", border: 1, borderColor: "background.paper" }} /> : null}
    </Box>
  );
  const tip = [t(`state.${code}`), decided ? t("tracking.decided") : null, state && state.version > 0 ? relative(state.at) : null].filter(Boolean).join(" · ");
  if (!decides) {
    return (
      <Tooltip title={tip}>
        <Box component="span" role="img" aria-label={told} sx={{ display: "inline-flex", p: 0.5 }}>
          {mark}
        </Box>
      </Tooltip>
    );
  }
  return (
    <>
      <Tooltip title={tip}>
        <ButtonBase aria-label={told} aria-haspopup="menu" onClick={(event) => setMenu(event.currentTarget)} sx={{ p: 0.5, borderRadius: "var(--k-shape-small)", "&:hover": { bgcolor: "action.hover" }, "&:focus-visible": { outline: 2, outlineStyle: "solid", outlineColor: "primary.main" } }}>
          {mark}
        </ButtonBase>
      </Tooltip>
      {menu ? (
        <Menu anchorEl={menu} open onClose={() => setMenu(null)}>
          {STATES.map((value) => (
            <MenuItem
              key={value}
              selected={decided && value === code}
              onClick={() => {
                setMenu(null);
                onDecide(value);
              }}
            >
              <ListItemIcon sx={{ color: LOOKS[value].color }}>
                <Icon name={LOOKS[value].icon} size="small" />
              </ListItemIcon>
              {t("tracking.decide.as", { state: t(`state.${value}`) })}
            </MenuItem>
          ))}
          {decided ? <Divider /> : null}
          {decided ? (
            <MenuItem
              onClick={() => {
                setMenu(null);
                onClear();
              }}
            >
              <ListItemIcon>
                <Icon name="undo" size="small" />
              </ListItemIcon>
              {t("tracking.decide.clear")}
            </MenuItem>
          ) : null}
        </Menu>
      ) : null}
    </>
  );
}
