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
 * The page of a tab of the administration: its groups, each with the links to its pages and a line about each, and for
 * the settings how many a module has and how many the campus changed. What failed and waits for somebody is told on the
 * first one.
 */

import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";
import ButtonBase from "@mui/material/ButtonBase";
import Stack from "@mui/material/Stack";
import Typography from "@mui/material/Typography";
import Link from "next/link";

import { Button, IconTile, SectionCard } from "@kampus/ui";

import type { ScopeSetting } from "../../api/types";
import { useI18n } from "../../i18n/I18nProvider";
import type { Report } from "../reports/types";
import { same } from "./settings/format";
import { ownPageOf, pageName, tabOf, type AdminPage } from "./sections";
import { useAdminMap } from "./useAdminMap";

/** Something that waits for whoever administers the campus, with the way to where it is seen to. */
function Attention({ message, href }: { readonly message: string; readonly href: string }) {
  const { t } = useI18n();
  return (
    <Alert
      severity="warning"
      action={
        <Button variant="text" size="small" href={href} aria-label={`${t("admin.attention.review")}: ${message}`}>
          {t("admin.attention.review")}
        </Button>
      }
    >
      {message}
    </Alert>
  );
}

/** The props of `AdminOverview`. */
export interface AdminOverviewProps {
  /** The tab asked for; the first the person has when it is none of theirs. */
  readonly tab: string | null;
  readonly settings: readonly ScopeSetting[];
  /** The permissions the person holds in the campus. */
  readonly can: readonly string[];
  /** The reports of the campus they may read. */
  readonly reports: readonly Report[];
  /** Whether something the platform does by itself failed and waits for somebody. */
  readonly failed: { readonly reactions: boolean; readonly tasks: boolean };
  /** Whether a plugin waits for a decision or does not run as it should. */
  readonly plugins: boolean;
}

/** `<AdminOverview tab="people" settings={settings} can={can} reports={reports} failed={{ reactions: false, tasks: true }} plugins={false} />` */
export function AdminOverview({ tab, settings, can, reports, failed, plugins }: AdminOverviewProps) {
  const { t } = useI18n();
  const map = useAdminMap(settings, can, reports);
  const shown = tabOf(map, tab);

  /** The line about a page: what it is for, or for the settings of a module how many there are. */
  const about = ({ module, label, about: line }: AdminPage) => {
    if (module === undefined) return t(line ?? `${label}.short`);
    const own = settings.filter((s) => s.module === module && ownPageOf(s.group) === null);
    const changed = own.filter((s) => !same(s.value, s.default_value)).length;
    return [t("admin.count.short", { n: own.length }), ...(changed ? [t("admin.count.edited", { n: changed })] : [])].join(" · ");
  };
  return (
    <Stack spacing={3}>
      {shown === map[0] && failed.reactions ? <Attention message={t("admin.attention.reactions")} href="/admin/system/failures" /> : null}
      {shown === map[0] && failed.tasks ? <Attention message={t("admin.attention.tasks")} href="/admin/system/tasks?state=failed" /> : null}
      {shown === map[0] && plugins ? <Attention message={t("admin.attention.plugins")} href="/admin/plugins" /> : null}
      {shown?.groups.map((group) => (
        <Box key={group.id} id={group.id} sx={{ scrollMarginBlockStart: 88 }}>
          <SectionCard title={t(group.label)} lead={t(`${group.label}.lead`)}>
            <Box component="ul" sx={{ m: 0, mx: -1.5, mb: -1.5, p: 0, listStyle: "none", display: "grid", columnGap: 2, rowGap: 0.5, gridTemplateColumns: { xs: "minmax(0, 1fr)", sm: "repeat(2, minmax(0, 1fr))", lg: "repeat(3, minmax(0, 1fr))" } }}>
              {group.pages.map((page) => (
                <Box component="li" key={page.href}>
                  <ButtonBase
                    component={Link}
                    href={page.href}
                    sx={{
                      inlineSize: "100%",
                      justifyContent: "flex-start",
                      alignItems: "flex-start",
                      gap: 2,
                      p: 1.5,
                      borderRadius: "var(--k-shape-large)",
                      textAlign: "start",
                      transition: "background-color .12s",
                      "&:hover, &:focus-visible": { bgcolor: "action.hover" },
                    }}
                  >
                    <IconTile name={page.icon} />
                    <Box sx={{ flex: 1, minInlineSize: 0 }}>
                      <Typography variant="subtitle2" component="span" sx={{ display: "block", fontWeight: 700 }}>
                        {pageName(t, page)}
                      </Typography>
                      <Typography variant="body2" component="span" color="text.secondary" sx={{ display: "block" }}>
                        {about(page)}
                      </Typography>
                    </Box>
                  </ButtonBase>
                </Box>
              ))}
            </Box>
          </SectionCard>
        </Box>
      ))}
    </Stack>
  );
}
