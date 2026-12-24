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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/** The menu of everything that may be done with one item: a button with three dots that names the item, and its actions. */

import IconButton from "@mui/material/IconButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import Tooltip from "@mui/material/Tooltip";
import Link from "next/link";
import { useState } from "react";

import { Icon } from "@kampus/ui";

/** Something that may be done with an item: a page it opens, or what it does. */
export interface ItemAction {
  readonly label: string;
  readonly icon: string;
  readonly href?: string;
  readonly onSelect?: () => void;
  /** Whether it takes something away. */
  readonly danger?: boolean;
}

/** The props of `ItemMenu`. */
export interface ItemMenuProps {
  /** What the menu is of, such as "Actions of Unit 1". */
  readonly label: string;
  /** The actions; what is false is left out. */
  readonly actions: readonly (ItemAction | false | undefined)[];
  readonly disabled?: boolean;
}

/** `<ItemMenu label={t("builder.actions.of", { name })} actions={[{ label, icon: "edit", onSelect }, may && {…}]} />` */
export function ItemMenu({ label, actions, disabled = false }: ItemMenuProps) {
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const close = () => setAnchor(null);
  const shown = actions.filter((one): one is ItemAction => Boolean(one));
  if (!shown.length) return null;
  return (
    <>
      <Tooltip title={label}>
        <span>
          <IconButton size="small" aria-label={label} aria-haspopup="menu" aria-expanded={anchor !== null} disabled={disabled} onClick={(event) => setAnchor(event.currentTarget)}>
            <Icon name="more_vert" size="small" />
          </IconButton>
        </span>
      </Tooltip>
      <Menu anchorEl={anchor} open={anchor !== null} onClose={close} slotProps={{ list: { "aria-label": label } }}>
        {shown.map((one) => (
          <MenuItem
            key={one.label}
            {...(one.href ? { component: Link, href: one.href } : {})}
            onClick={() => {
              close();
              one.onSelect?.();
            }}
            sx={one.danger ? { color: "error.main" } : undefined}
          >
            <ListItemIcon sx={{ color: "inherit" }}>
              <Icon name={one.icon} size="small" />
            </ListItemIcon>
            {one.label}
          </MenuItem>
        ))}
      </Menu>
    </>
  );
}
