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

/** The words of the campus in a language asked with `?language=`, read on the server. */

import type { Metadata } from "next";

import { optional } from "../../../../../api/server";
import { TermsEditor, type TermView } from "../../../../../features/admin/appearance/TermsEditor";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { signedInAccount } from "../../../../../features/session/current-account";
import { gendersOf } from "../../../../../i18n/bundles";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.terms")} · ${t("admin.title")}` };
}

/** The props of the page. */
interface TermsProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The words of the campus. */
export default async function TermsPage({ searchParams }: TermsProps) {
  await openAdmin("/admin/appearance/terms");
  const asked = (await searchParams)["language"];
  const { language: own, languages } = await requestI18n();
  const language = typeof asked === "string" && languages.includes(asked) ? asked : own;
  const campus = (await signedInAccount()).campus;
  const terms = await optional<TermView[]>(`/customise/scopes/${campus}/terms?language=${language}`, []);
  return <TermsEditor key={language} scope={campus} language={language} genders={gendersOf(language)} terms={terms} />;
}
