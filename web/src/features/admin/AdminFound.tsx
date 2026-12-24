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

/** What a search of the administration finds: the pages first, then the settings, each with where it is. */

import List from "@mui/material/List";
import ListItem from "@mui/material/ListItem";
import ListItemButton from "@mui/material/ListItemButton";
import ListItemIcon from "@mui/material/ListItemIcon";
import ListItemText from "@mui/material/ListItemText";
import Paper from "@mui/material/Paper";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { Icon } from "@kampus/ui";

import { useI18n } from "../../i18n/I18nProvider";
import { componentName, settingHint, settingName } from "../../i18n/names";
import type { AdminSearchProps } from "./AdminSearch";
import { pageName, pageOf, pagesOf, settingHref } from "./sections";

/** How many settings a search lists. */
const SHOWN = 12;

/** The props of `AdminFound`. */
export interface AdminFoundProps extends AdminSearchProps {
  /** What the person wrote. */
  readonly query: string;
  /** Called when they choose something found. */
  readonly onChosen: () => void;
}

/** `<AdminFound map={map} settings={settings} query={query} onChosen={leave} />` */
export function AdminFound({ map, settings, query, onChosen }: AdminFoundProps) {
  const { t } = useI18n();
  const words = query.trim().toLowerCase();
  const holds = (...texts: readonly string[]) => texts.some((text) => text.toLowerCase().includes(words));
  const pages = pagesOf(map)
    .filter((page) => holds(pageName(t, page), page.module ? componentName(t, page.module) : ""))
    .map((page) => ({ href: page.href, icon: page.icon, name: pageName(t, page), place: t(pageOf(map, page.href)?.tab.label ?? page.label) }));
  const set = settings
    .filter((s) => holds(settingName(t, s.key, s.summary), settingHint(t, s.key) ?? "", s.key))
    .slice(0, SHOWN)
    .map((s) => {
      const href = settingHref(map, s);
      const at = pageOf(map, href.slice(0, href.indexOf("#")));
      return { href, icon: "tune", name: settingName(t, s.key, s.summary), place: at ? pageName(t, at.page) : componentName(t, s.module) };
    });
  const found = [...pages, ...set];
  return (
    <Paper elevation={8} sx={{ position: "absolute", insetInline: 0, insetBlockStart: "calc(100% + 6px)", zIndex: "modal", p: 1, borderRadius: "var(--k-shape-large)", maxBlockSize: "min(60vh, 460px)", overflowY: "auto" }}>
      {found.length === 0 ? (
        <Typography variant="body2" color="text.secondary" sx={{ px: 1.5, py: 1 }} role="status">
          {t("admin.search.none", { q: query.trim() })}
        </Typography>
      ) : (
        <List disablePadding aria-label={t("admin.search.results")}>
          {found.map(({ href, icon, name, place }) => (
            <ListItem key={href} disablePadding>
              <ListItemButton component={Link} href={href} onClick={onChosen} sx={{ borderRadius: "var(--k-shape-borderRadius)" }}>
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
  );
}
