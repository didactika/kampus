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

/** The home of a person as it resolves for them, read only and with nobody's content: what a template gives them. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../api/server";
import type { Layout, Me, Profile } from "../../../../../../../api/types";
import { nameOf } from "../../../../../../../features/account/names";
import { openAdmin } from "../../../../../../../features/admin/open-admin";
import { WidgetPlaceholder } from "../../../../../../../features/admin/templates/WidgetPlaceholder";
import { labelOf, type TemplateView } from "../../../../../../../features/admin/templates/types";
import { DASHBOARD } from "../../../../../../../features/dashboard/default-layout";
import { ArrangedPage } from "../../../../../../../features/layouts/ArrangedPage";
import { PageHeader } from "../../../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../../../i18n/server";

/** The props of the page. */
interface PreviewProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.templates.preview")} · ${t("admin.title")}` };
}

/** The home of a person, previewed. */
export default async function PreviewPage({ params, searchParams }: PreviewProps) {
  await openAdmin("/admin/appearance/templates");
  const { id } = await params;
  const person = (await searchParams)["for"];
  if (typeof person !== "string") notFound();
  const { t, or, language } = await requestI18n();
  const [template, account, profile] = await Promise.all([
    optional<TemplateView | null>(`/customise/templates/${id}`, null),
    optional<Me | null>(`/identity/accounts/${person}`, null),
    optional<Profile | null>(`/users/accounts/${person}/profile`, null),
  ]);
  if (!template || !account) notFound();
  const layout = await optional<Layout | null>(`/customise/scopes/${account.scope}/layouts/${DASHBOARD}?for=${person}`, null);
  if (!layout) notFound();
  const origin = layout.origin as { readonly from: string; readonly template?: string };
  const widgets = layout.placements.map((placement) => ({ placement, node: <WidgetPlaceholder icon="widgets" name={or(`${placement.widget}.name`, placement.widget)} about="" /> }));
  const why = origin.from === "template" ? (origin.template === id ? t("admin.templates.preview.this") : t("admin.templates.preview.other")) : origin.from === "scope" ? t("admin.templates.preview.scope") : t("admin.templates.preview.declared");
  return (
    <>
      <PageHeader title={t("admin.templates.preview.of", { name: nameOf(profile, account) })} lead={why} back={{ href: `/admin/appearance/templates/${id}?tab=apply`, label: labelOf(template, language) }} />
      <ArrangedPage scope={account.scope} pageKind={DASHBOARD} grid={{ columns: layout.grid.columns, row: layout.grid.row_pixels }} widgets={widgets} editable={false} available={[]} />
    </>
  );
}
