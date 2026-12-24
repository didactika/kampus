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
 * The pages of one thing (a course, an activity, an area of the administration) as tabs that stay on every one of them.
 * They are links, so each opens in a window of its own and the page open is told as such. The tabs that do not fit go,
 * from the last one, into a menu at the end, after which come the pages always kept there because they are rarely used;
 * the page open never hides: it takes the place of the last tab that fits.
 */

import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Divider from "@mui/material/Divider";
import ListItemIcon from "@mui/material/ListItemIcon";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import { useTheme } from "@mui/material/styles";
import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";

import { Icon } from "../../components/Icon";
import { fitting } from "./fitting";

/** A page in the tabs. */
export interface NavTab {
  /** What tells it apart. */
  readonly id: string;
  readonly label: string;
  readonly icon?: string;
  /** Its address; without one it is something to do, and `onSelect` does it. */
  readonly href?: string;
  /** What it does, for one without an address. */
  readonly onSelect?: () => void;
  /** A short fact after its name, such as how many wait. */
  readonly badge?: ReactNode;
}

/** The props of `NavTabs`. */
export interface NavTabsProps {
  /** What the pages are of, for assistive technology. */
  readonly label: string;
  /** The pages, the most used first. */
  readonly tabs: readonly NavTab[];
  /** The pages rarely used, always in the menu at the end. */
  readonly more?: readonly NavTab[];
  /** The name of that menu. */
  readonly moreLabel: string;
  /** The page open, among the tabs or in the menu. */
  readonly current?: string;
  /** Smaller, for the tabs of something inside something else that has its own. */
  readonly dense?: boolean;
}

/** On the server nothing is measured, and React asks for no layout effect there. */
const useMeasured = typeof window === "undefined" ? useEffect : useLayoutEffect;

/** `<NavTabs label="Physics" tabs={[{ id: "grades", label: "Grades", href: "…" }]} moreLabel="More" current="grades" />` */
export function NavTabs({ label, tabs, more = [], moreLabel, current, dense = false }: NavTabsProps) {
  const list = useRef<HTMLUListElement>(null);
  const widths = useRef<Readonly<Record<string, number>>>({});
  const [shown, setShown] = useState<readonly string[] | null>(null);
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const menu = useId();
  // An address of the menu opens as one of the tabs does: with the link of the router, when the theme has it.
  const link = useTheme().components?.MuiButtonBase?.defaultProps?.LinkComponent ?? "a";
  const signature = `${dense} ${tabs.map((tab) => `${tab.id} ${tab.label}`).join("|")}`;
  const always = more.length > 0;

  /** Chooses what shows from the room there is and the width of each tab, known since they were all there. */
  const arrange = useCallback(() => {
    const element = list.current;
    if (!element) return;
    const found = element.querySelectorAll<HTMLElement>("[data-tab]");
    const known = { ...widths.current };
    for (const item of found) known[item.dataset["tab"]!] = item.getBoundingClientRect().width;
    widths.current = known;
    const next = fitting(tabs.map((tab) => ({ id: tab.id, width: known[tab.id] ?? 0 })), element.clientWidth, known[""] ?? 0, always, current);
    setShown((was) => (was && was.join() === next.join() ? was : next));
  }, [signature, always, current]);

  // Other tabs are other widths: they are all drawn once to be measured, before the browser paints.
  const drawn = useRef(signature);
  useMeasured(() => {
    if (drawn.current !== signature) {
      drawn.current = signature;
      widths.current = {};
      setShown(null);
      return;
    }
    arrange();
  });
  useEffect(() => {
    const element = list.current;
    if (!element) return undefined;
    const observer = new ResizeObserver(arrange);
    observer.observe(element);
    return () => observer.disconnect();
  }, [arrange]);
  // The first widths may be those of another typeface, until the one of the theme is read.
  useEffect(() => {
    let here = true;
    void document.fonts?.ready.then(() => {
      if (!here) return;
      widths.current = {};
      setShown(null);
    });
    return () => {
      here = false;
    };
  }, []);

  const visible = shown ? tabs.filter((tab) => shown.includes(tab.id)) : tabs;
  const folded = shown ? tabs.filter((tab) => !shown.includes(tab.id)) : [];
  const here = more.find((tab) => tab.id === current);
  const look = (on: boolean) => ({
    position: "relative",
    display: "inline-flex",
    alignItems: "center",
    gap: 1,
    px: { xs: 1.5, sm: 2 },
    minBlockSize: dense ? 40 : 48,
    whiteSpace: "nowrap",
    typography: "subtitle2",
    borderRadius: "var(--k-shape-small) var(--k-shape-small) 0 0",
    color: on ? "primary.main" : "text.secondary",
    textDecoration: "none",
    "&:hover": { color: "primary.main", bgcolor: "action.hover" },
    "&:focus-visible": { outline: "3px solid color-mix(in srgb, var(--k-palette-primary-main) 45%, transparent)", outlineOffset: -3 },
    "&::after": { content: '""', position: "absolute", insetInline: 0, insetBlockEnd: 0, blockSize: 3, borderRadius: "3px 3px 0 0", backgroundImage: on ? "var(--k-palette-gradient-primary)" : "none" },
  });
  const face = (tab: NavTab) => (
    <>
      {tab.icon && !dense ? <Icon name={tab.icon} size="small" /> : null}
      {tab.label}
      {tab.badge}
    </>
  );
  /** A page of the menu. */
  const item = (tab: NavTab) => (
    <MenuItem
      key={tab.id}
      selected={tab.id === current}
      aria-current={tab.id === current ? "page" : undefined}
      onClick={() => {
        setAnchor(null);
        tab.onSelect?.();
      }}
      {...(tab.href ? { component: link, href: tab.href } : {})}
    >
      {tab.icon ? (
        <ListItemIcon>
          <Icon name={tab.icon} size="small" />
        </ListItemIcon>
      ) : null}
      {tab.label}
    </MenuItem>
  );
  return (
    <Box component="nav" aria-label={label} sx={{ borderBottom: 1, borderColor: "divider", minInlineSize: 0 }}>
      <Box component="ul" ref={list} sx={{ display: "flex", listStyle: "none", m: 0, p: 0, overflow: "clip", overflowClipMargin: 4, minInlineSize: 0 }}>
        {visible.map((tab) => (
          <Box component="li" key={tab.id} data-tab={tab.id} sx={{ flex: "none" }}>
            <ButtonBase {...(tab.href ? { href: tab.href } : { onClick: tab.onSelect })} aria-current={tab.id === current ? "page" : undefined} sx={look(tab.id === current)}>
              {face(tab)}
            </ButtonBase>
          </Box>
        ))}
        {always || folded.length || !shown ? (
          <Box component="li" data-tab="" sx={{ flex: "none", visibility: always || folded.length ? "visible" : "hidden" }}>
            <ButtonBase aria-label={here ? `${moreLabel}: ${here.label}` : undefined} aria-haspopup="menu" aria-expanded={anchor ? true : undefined} aria-controls={anchor ? menu : undefined} onClick={(event) => setAnchor(event.currentTarget)} sx={look(Boolean(here))}>
              {here ? here.label : moreLabel}
              <Icon name="keyboard_arrow_down" size="small" />
            </ButtonBase>
          </Box>
        ) : null}
      </Box>
      <Menu id={menu} anchorEl={anchor} open={Boolean(anchor)} onClose={() => setAnchor(null)} slotProps={{ list: { "aria-label": moreLabel }, paper: { sx: { minInlineSize: 200, mt: 0.5 } } }}>
        {folded.map(item)}
        {folded.length && always ? <Divider key="fold" sx={{ my: 0.5 }} /> : null}
        {more.map(item)}
      </Menu>
    </Box>
  );
}
