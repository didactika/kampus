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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** A plugin of the campus, with `?tab=failures` for how it failed. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { PluginDetail, PluginFailurePage } from "../../../../../api/types";
import { openAdmin } from "../../../../../features/admin/open-admin";
import { failuresAddress } from "../../../../../features/admin/plugins/addresses";
import { PluginPage, type PluginTab } from "../../../../../features/admin/plugins/PluginPage";
import { pluginName } from "../../../../../features/admin/plugins/words";
import { TABLE_SIZE } from "../../../../../features/lists/pages";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface PluginProps {
  readonly params: Promise<{ readonly component: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The plugin asked for, or none. */
async function asked(params: PluginProps["params"]): Promise<PluginDetail | null> {
  const component = decodeURIComponent((await params).component);
  return optional<PluginDetail | null>(`/plugins/installations/${encodeURIComponent(component)}`, null);
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: PluginProps): Promise<Metadata> {
  const [{ t, language }, plugin] = await Promise.all([requestI18n(), asked(params)]);
  return { title: `${plugin ? pluginName(t, language, plugin) : t("admin.page.plugins")} · ${t("admin.title")}` };
}

/** A plugin. */
export default async function OnePluginPage({ params, searchParams }: PluginProps) {
  await openAdmin("/admin/plugins");
  const plugin = await asked(params);
  if (!plugin) notFound();
  const tab: PluginTab = (await searchParams)["tab"] === "failures" && plugin.kind === "installed" && plugin.state !== "waiting" ? "failures" : "about";
  const address = failuresAddress(plugin.component)(TABLE_SIZE);
  const page = tab === "failures" ? await optional<PluginFailurePage | null>(address, null) : null;
  return <PluginPage key={plugin.component} plugin={plugin} tab={tab} failures={page && { address, page }} />;
}
