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

/**
 * A page of a plugin the campus installed: `/local/register` is the one it opens at, and `/local/register/entries/2027`
 * another of them with what follows it. The plugin says what it shows for the person, who holds the permission the
 * plugin asks for it, or finds nothing there.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { ApiError } from "../../../../../api/problem";
import { serverApi } from "../../../../../api/server";
import type { PluginShown } from "../../../../../api/types";
import { LazyPluginView } from "../../../../../features/plugins/LazyPluginView";
import { pageSource, viewIn, type Source } from "../../../../../features/plugins/place";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface PluginPageProps {
  readonly params: Promise<{ readonly plugin: string; readonly path?: readonly string[] }>;
  readonly searchParams: Promise<Readonly<Record<string, string | readonly string[] | undefined>>>;
}

/** What the page shows, where its actions go and what it is called. */
async function opened({ params, searchParams }: PluginPageProps): Promise<{ readonly shown: PluginShown; readonly source: Source; readonly name: string | undefined }> {
  await signedInAccount();
  const [{ plugin, path = [] }, asked, { language, timeZone, plugins }] = await Promise.all([params, searchParams, requestI18n()]);
  const component = `local_${plugin}`;
  const query = new URLSearchParams(Object.entries(asked).flatMap(([key, value]) => (typeof value === "string" ? [value] : (value ?? [])).map((one) => [key, one])));
  const source = pageSource(component, path.map(decodeURIComponent), query.toString());
  try {
    const shown = await serverApi<PluginShown>(viewIn(source, language, timeZone));
    return { shown, source, name: plugins.texts[`${component}.page.${path[0] ?? "index"}`] };
  } catch (failure) {
    if (failure instanceof ApiError && failure.status === 404) notFound();
    throw failure;
  }
}

/** The title of the page, as the plugin says it. */
export async function generateMetadata(props: PluginPageProps): Promise<Metadata> {
  const { shown, name } = await opened(props);
  return { title: shown.view.title ?? name ?? shown.plugin };
}

/** The page. */
export default async function PluginPage(props: PluginPageProps) {
  const { shown, source, name } = await opened(props);
  return <LazyPluginView shown={shown} source={source} {...(name ? { name } : {})} />;
}
