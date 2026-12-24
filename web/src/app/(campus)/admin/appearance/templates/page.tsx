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

/** The page templates of the campus, by kind of page. */

import type { Metadata } from "next";

import { optional } from "../../../../../api/server";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { TemplatesList } from "../../../../../features/admin/templates/TemplatesList";
import { TEMPLATE_KINDS, type TemplateSummary } from "../../../../../features/admin/templates/types";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.templates")} · ${t("admin.title")}` };
}

/** The props of the page. */
interface TemplatesProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The templates of a kind of page in the campus, with those of the scopes above. */
export default async function TemplatesPage({ searchParams }: TemplatesProps) {
  await openAdmin("/admin/appearance/templates");
  const asked = (await searchParams)["kind"];
  const kind = TEMPLATE_KINDS.find((value) => value === asked) ?? "customise.dashboard";
  const account = await signedInAccount();
  const listed = await optional<{ readonly items: readonly TemplateSummary[] }>(`/customise/scopes/${account.campus}/templates?page_kind=${kind}`, { items: [] });
  return <TemplatesList key={kind} campus={account.campus} mine={account.scope} kind={kind} templates={listed.items} />;
}
