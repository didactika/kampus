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
 * What is around every page of the administration: its name, a search over every page and setting, and its tabs, which
 * stay as the person goes from one page to another. A page inside a tab says the tab and the group it is in. On the
 * first page the name is its title; on the others it leads back to it.
 */

import Box from "@mui/material/Box";
import Breadcrumbs from "@mui/material/Breadcrumbs";
import MuiLink from "@mui/material/Link";
import Typography from "@mui/material/Typography";
import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import type { ReactNode } from "react";

import { NavTabs } from "@kampus/ui";

import type { ScopeSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import type { Report } from "../reports/types";
import { WithinFrame } from "../shell/WithinFrame";
import { AdminSearch } from "./AdminSearch";
import { pageName, pageOf, tabHref, tabOf } from "./sections";
import { useAdminMap } from "./useAdminMap";

/** The first page of the administration, which holds a page of links for each tab. */
const FIRST = "/admin";

/** The props of `AdminFrame`. */
export interface AdminFrameProps {
  /** The settings of the campus the person may change, for the map and the search. */
  readonly settings: readonly ScopeSetting[];
  /** The permissions the person holds in the campus, for the pages of the map. */
  readonly can: readonly string[];
  /** The reports of the campus they may read. */
  readonly reports: readonly Report[];
  readonly children: ReactNode;
}

/** `<AdminFrame settings={settings} can={can} reports={reports}>{page}</AdminFrame>` */
export function AdminFrame({ settings, can, reports, children }: AdminFrameProps) {
  const { t } = useI18n();
  const path = usePathname();
  const asked = useSearchParams().get("tab");
  const map = useAdminMap(settings, can, reports);
  const first = path === FIRST;
  const here = pageOf(map, path);
  const tab = first ? tabOf(map, asked) : here?.tab;
  return (
    <Box>
      <Box component="header" sx={{ mb: 3 }}>
        <Box sx={{ display: "flex", flexDirection: { xs: "column", sm: "row" }, alignItems: { sm: "center" }, justifyContent: "space-between", gap: 1.5, mb: 1 }}>
          {first ? (
            <Typography variant="h3" component="h1">
              {t("admin.title")}
            </Typography>
          ) : (
            <MuiLink component={Link} href={FIRST} variant="h3" color="text.primary" underline="hover">
              {t("admin.title")}
            </MuiLink>
          )}
          <AdminSearch map={map} settings={settings} />
        </Box>
        <NavTabs label={t("admin.sections")} moreLabel={t("nav.more")} current={tab?.id} tabs={map.map(({ id, label }) => ({ id, label: t(label), href: tabHref(id) }))} />
      </Box>
      {here && !first ? (
        <Breadcrumbs aria-label={t("admin.trail")} sx={{ typography: "body2", mb: 0.5 }}>
          <MuiLink component={Link} href={tabHref(here.tab.id)} variant="body2" color="text.secondary" underline="hover">
            {t(here.tab.label)}
          </MuiLink>
          {t(here.group.label) === pageName(t, here.page) || t(here.group.label) === t(here.tab.label) ? null : (
            <MuiLink component={Link} href={`${tabHref(here.tab.id)}#${here.group.id}`} variant="body2" color="text.secondary" underline="hover">
              {t(here.group.label)}
            </MuiLink>
          )}
          {path === here.page.href ? null : (
            <MuiLink component={Link} href={here.page.href} variant="body2" color="text.secondary" underline="hover">
              {pageName(t, here.page)}
            </MuiLink>
          )}
        </Breadcrumbs>
      ) : null}
      <WithinFrame spaced>{children}</WithinFrame>
    </Box>
  );
}
