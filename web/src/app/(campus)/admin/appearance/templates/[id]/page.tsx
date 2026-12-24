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

/** A page template: its arrangement, whom or what it reaches, and how it applies. */

import Typography from "@mui/material/Typography";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../api/server";
import type { Layout, RoleView } from "../../../../../../api/types";
import { openAdmin } from "../../../../../../features/admin/open-admin";
import { roleName } from "../../../../../../features/admin/roles/words";
import { ApplyPanel } from "../../../../../../features/admin/templates/ApplyPanel";
import { AudienceEditor } from "../../../../../../features/admin/templates/AudienceEditor";
import { TemplateTabs } from "../../../../../../features/admin/templates/TemplateTabs";
import { labelOf, type Reach, TEMPLATE_TABS, type TemplateView } from "../../../../../../features/admin/templates/types";
import { WidgetPlaceholder } from "../../../../../../features/admin/templates/WidgetPlaceholder";
import { categoriesOf } from "../../../../../../features/courses/catalogue";
import { ArrangedPage } from "../../../../../../features/layouts/ArrangedPage";
import { signedInAccount } from "../../../../../../features/session/current-account";
import { requestI18n } from "../../../../../../i18n/server";

/** The props of the page. */
interface TemplateProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: TemplateProps): Promise<Metadata> {
  const { t, language } = await requestI18n();
  const template = await optional<TemplateView | null>(`/customise/templates/${(await params).id}`, null);
  return { title: `${template ? labelOf(template, language) : t("admin.page.templates")} · ${t("admin.title")}` };
}

/** A page template of the campus. */
export default async function TemplatePage({ params, searchParams }: TemplateProps) {
  await openAdmin("/admin/appearance/templates");
  const { id } = await params;
  const asked = (await searchParams)["tab"];
  const tab = TEMPLATE_TABS.find((value) => value === asked) ?? "arrangement";
  const [{ campus }, { t, or }, template] = await Promise.all([signedInAccount(), requestI18n(), optional<TemplateView | null>(`/customise/templates/${id}`, null)]);
  if (!template || template.inherited) notFound();
  const personal = template.page_kind === "customise.dashboard";

  if (tab === "arrangement") {
    const layout = await optional<Layout | null>(`/customise/templates/${id}/layout`, null);
    if (!layout) notFound();
    const widgets = layout.placements.map((placement) => {
      const declared = layout.widgets.find((w) => w.code === placement.widget);
      return { placement, node: <WidgetPlaceholder icon={declared?.icon || "widgets"} name={or(`${placement.widget}.name`, placement.widget)} about={declared ? or(`${declared.code}.about`, declared.summary) : ""} /> };
    });
    return (
      <TemplateTabs template={template} tab={tab}>
        <Typography variant="body2" color="text.secondary">
          {t("admin.templates.arrangement.hint")}
        </Typography>
        <ArrangedPage scope={template.scope} pageKind={template.page_kind} grid={{ columns: layout.grid.columns, row: layout.grid.row_pixels }} widgets={widgets} editable={layout.editable} lockable={layout.lockable} available={layout.widgets} endpoint={`/customise/templates/${id}/layout`} resettable={false} />
      </TemplateTabs>
    );
  }

  if (tab === "audience") {
    const [tree, roles, groups] = await Promise.all([
      categoriesOf(campus),
      personal ? optional<RoleView[]>(`/access/scopes/${campus}/roles`, []) : Promise.resolve([] as RoleView[]),
      personal ? optional<{ readonly id: string; readonly name: string }[]>(`/users/scopes/${campus}/system-groups`, []) : Promise.resolve([]),
    ]);
    const categories = tree.map((c) => ({ value: c.scope, label: c.path, group: t("admin.templates.audience.group.categories") }));
    return (
      <TemplateTabs template={template} tab={tab}>
        <AudienceEditor
          campus={campus}
          template={template}
          personal={personal}
          roles={roles.filter((r) => r.kinds.includes("course") || r.kinds.includes("category") || r.kinds.includes("campus")).map((r) => ({ id: r.id, name: roleName(t, r) }))}
          categories={categories}
          systemGroups={groups.map((g) => ({ value: g.id, label: g.name }))}
        />
      </TemplateTabs>
    );
  }

  const reach = await optional<Reach>(`/customise/templates/${id}/reach`, { reached: 0, own: 0 });
  return (
    <TemplateTabs template={template} tab={tab}>
      <ApplyPanel campus={campus} template={template} reach={reach} personal={personal} />
    </TemplateTabs>
  );
}
