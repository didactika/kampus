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

/** A menu of the campus asked with `?kind=`, read on the server. */

import type { Metadata } from "next";

import { optional } from "../../../../../api/server";
import type { Menu } from "../../../../../api/types";
import { MenusEditor } from "../../../../../features/admin/appearance/MenusEditor";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { usualMenu } from "../../../../../features/navigation/places";
import { signedInAccount } from "../../../../../features/session/current-account";
import { translator } from "../../../../../i18n/bundles";
import { requestI18n } from "../../../../../i18n/server";

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.menus")} · ${t("admin.title")}` };
}

/** The props of the page. */
interface MenusProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** A menu of the campus; the main one starts from the places the campus shows until it sets its own. */
export default async function MenusPage({ searchParams }: MenusProps) {
  await openAdmin("/admin/appearance/menus");
  const asked = (await searchParams)["kind"];
  const kind = asked === "customise.footer" ? "customise.footer" : "customise.main";
  const campus = (await signedInAccount()).campus;
  const [menu, { t, language, languages }] = await Promise.all([optional<Menu | null>(`/customise/scopes/${campus}/menus/${kind}`, null), requestI18n()]);
  const usual = kind === "customise.main" ? usualMenu(languages, (spoken, name) => (spoken === language ? t(name) : translator(spoken)(name))) : [];
  const origin = menu?.origin as { readonly from: string; readonly scope?: string } | undefined;
  return <MenusEditor key={kind} scope={campus} kind={kind} items={menu?.items.length ? menu.items : usual} own={origin?.from === "scope" && origin.scope === campus} />;
}
