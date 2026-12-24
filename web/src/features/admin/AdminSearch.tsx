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
 * The search of the administration, at hand on every page of it: it finds pages by their name and settings by their
 * name, their help and their key, and leads to them. What it finds opens under it and closes with Escape, with a click
 * elsewhere, or once the person leaves it.
 */

import Box from "@mui/material/Box";
import InputAdornment from "@mui/material/InputAdornment";
import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import OutlinedInput from "@mui/material/OutlinedInput";
import Paper from "@mui/material/Paper";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { useRef, useState } from "react";

import { Icon } from "@kampus/ui";

import type { ScopeSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import { componentName, settingHint, settingName } from "../../i18n/names";
import { pageOf, pagesOf, settingHref, type AdminTab } from "./sections";

/** How many settings a search lists. */
const SHOWN = 12;

/** The props of `AdminSearch`. */
export interface AdminSearchProps {
  readonly map: readonly AdminTab[];
  /** The settings the person may change. */
  readonly settings: readonly ScopeSetting[];
}

/** Something found: what it is, where it is and its address. */
interface Found {
  readonly href: string;
  readonly icon: string;
  readonly name: string;
  readonly place: string;
}

/** `<AdminSearch map={map} settings={settings} />` */
export function AdminSearch({ map, settings }: AdminSearchProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  const words = query.trim().toLowerCase();

  /** What holds the words written: the pages first, then the settings. */
  const search = (): readonly Found[] => {
    const holds = (...texts: readonly string[]) => texts.some((text) => text.toLowerCase().includes(words));
    const pages = pagesOf(map)
      .filter((page) => holds(t(page.label)))
      .map((page) => ({ href: page.href, icon: page.icon, name: t(page.label), place: t(pageOf(map, page.href)?.tab.label ?? page.label) }));
    const found = settings.filter((s) => holds(settingName(t, s.key, s.summary), settingHint(t, s.key) ?? "", s.key));
    return [...pages, ...found.slice(0, SHOWN).map((s) => ({ href: settingHref(s), icon: "tune", name: settingName(t, s.key, s.summary), place: componentName(t, s.module) }))];
  };
  const found = open && words ? search() : null;
  const leave = () => {
    setOpen(false);
    setQuery("");
  };
  return (
    <Box
      role="search"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
      }}
      onKeyDown={(event) => {
        if (event.key !== "Escape" || !open) return;
        event.preventDefault();
        setOpen(false);
        field.current?.focus();
      }}
      sx={{ position: "relative", inlineSize: { xs: "100%", sm: 340 } }}
    >
      <OutlinedInput
        fullWidth
        type="search"
        placeholder={t("admin.search.all")}
        value={query}
        onChange={(event) => {
          setQuery(event.target.value);
          setOpen(true);
        }}
        onFocus={() => setOpen(true)}
        inputRef={field}
        inputProps={{ "aria-label": t("admin.search.all") }}
        startAdornment={
          <InputAdornment position="start">
            <Icon name="search" size="small" />
          </InputAdornment>
        }
        sx={{ borderRadius: "var(--k-shape-full)", pl: 1.5, "& input": { pl: 0.5 } }}
      />
      {found ? (
        <Paper elevation={8} sx={{ position: "absolute", insetInline: 0, insetBlockStart: "calc(100% + 6px)", zIndex: "modal", p: 1, borderRadius: "var(--k-shape-large)", maxBlockSize: "min(60vh, 460px)", overflowY: "auto" }}>
          {found.length === 0 ? (
            <Typography variant="body2" color="text.secondary" sx={{ px: 1.5, py: 1 }} role="status">
              {t("admin.search.none", { q: query.trim() })}
            </Typography>
          ) : (
            <List disablePadding aria-label={t("admin.search.results")}>
              {found.map(({ href, icon, name, place }) => (
                <ListItem key={href} disablePadding>
                  <ListItemButton component={Link} href={href} onClick={leave} sx={{ borderRadius: "var(--k-shape-borderRadius)" }}>
                    <ListItemIcon sx={{ minInlineSize: 34 }}>
                      <Icon name={icon} size="small" />
                    </ListItemIcon>
                    <ListItemText primary={name} secondary={place} slotProps={{ primary: { variant: "body2", sx: { fontWeight: 600 } } }} />
                  </ListItemButton>
                </ListItem>
              ))}
            </List>
          )}
        </Paper>
      ) : null}
    </Box>
  );
}
