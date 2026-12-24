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

/** How the catalogue of the campus looks: its filters, the fields of its cards, its orders and its saved searches. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import { CatalogueSettings } from "../../../../../features/admin/catalogue/CatalogueSettings";
import { SavedSearches } from "../../../../../features/admin/catalogue/SavedSearches";
import type { CatalogueConfigView, PublicField, SavedSearchView } from "../../../../../features/admin/catalogue/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { categoriesOf } from "../../../../../features/courses/catalogue";
import { signedInAccount } from "../../../../../features/session/current-account";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.catalogue")} · ${t("admin.title")}` };
}

/** A custom field as the campus lists it. */
interface FieldRow extends PublicField {
  readonly visibility: string;
}

/** The catalogue of the campus, for whoever manages its categories. */
export default async function CataloguePage() {
  await openAdmin("/admin/appearance/catalogue");
  const [{ campus }, { t }] = await Promise.all([signedInAccount(), requestI18n()]);
  const [config, searches, fields, categories] = await Promise.all([
    optional<CatalogueConfigView | null>(`/courses/campuses/${campus}/catalogue/config`, null),
    optional<SavedSearchView[]>(`/courses/campuses/${campus}/saved-searches`, []),
    optional<FieldRow[]>(`/customise/scopes/${campus}/fields?kind=courses.course`, []),
    categoriesOf(campus),
  ]);
  if (!config) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("admin.page.catalogue")} lead={t("admin.catalogue.lead")} />
      <CatalogueSettings campus={campus} config={config} fields={fields.filter((f) => f.visibility === "public").map((f) => ({ id: f.id, code: f.code, name: f.name, type: f.type }))} />
      <SavedSearches campus={campus} searches={searches} categories={categories.map((c) => ({ value: c.id, label: c.path }))} sorts={config.sorts.entries.map((e) => ({ value: e.code, label: e.label }))} />
    </Stack>
  );
}
