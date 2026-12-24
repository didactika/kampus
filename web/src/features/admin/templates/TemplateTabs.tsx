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

/** The head of a page template: its name, the way back to the templates and its tabs. */

import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Link from "next/link";
import type { ReactNode } from "react";

import { Icon, StatusBadge } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { labelOf, TEMPLATE_TABS, type TemplateTab, type TemplateView } from "./types";

/** The icon of each tab. */
const ICONS: Readonly<Record<TemplateTab, string>> = { arrangement: "dashboard_customize", audience: "groups", apply: "task_alt" };

/** `<TemplateTabs template={template} tab="arrangement">…</TemplateTabs>` */
export function TemplateTabs({ template, tab, children }: { readonly template: TemplateView; readonly tab: TemplateTab; readonly children: ReactNode }) {
  const { t, language } = useI18n();
  const base = `/admin/appearance/templates/${template.id}`;
  return (
    <Stack spacing={2.5}>
      <PageHeader
        title={labelOf(template, language)}
        lead={t(`admin.templates.kind.${template.page_kind}`)}
        back={{ href: `/admin/appearance/templates?kind=${template.page_kind}`, label: t("admin.page.templates") }}
        meta={template.locked ? <StatusBadge tone="warning" label={t("admin.templates.locked")} /> : undefined}
        tabs={
          <Tabs value={tab} aria-label={labelOf(template, language)}>
            {TEMPLATE_TABS.map((value) => (
              <Tab key={value} value={value} component={Link} href={value === "arrangement" ? base : `${base}?tab=${value}`} label={t(`admin.templates.tab.${value}`)} icon={<Icon name={ICONS[value]} size="small" />} iconPosition="start" />
            ))}
          </Tabs>
        }
      />
      {children}
    </Stack>
  );
}
