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
 * The widget of a plugin the campus installed, on a page. The plugin draws nothing: it answers what to show at that
 * place for the person, and the campus draws it as any other card, saying which plugin it comes from. A widget with
 * nothing to show leaves no room, and one that is not on the page yet, such as in an arrangement that is being tried, is
 * told by its name.
 */

import type { ReactNode } from "react";

import { serverApi } from "../../api/server";
import { ApiError } from "../../api/problem";
import type { Placement, PluginShown } from "../../api/types";
import type { WidgetSize } from "../../host/widget";
import { heightOf } from "../../host/widget";
import { requestI18n } from "../../i18n/server";
import { LazyPluginView } from "./LazyPluginView";
import { WidgetStandIn } from "./WidgetStandIn";
import { viewIn, widgetSource, type WidgetPage } from "./place";

/** What a widget of an installed plugin shows at its place, or nothing. */
export async function installedWidget(placement: Placement, page: WidgetPage | undefined, size: WidgetSize): Promise<ReactNode> {
  const standIn = <WidgetStandIn code={placement.widget} />;
  if (!page) return standIn;
  const { language, timeZone } = await requestI18n();
  const source = widgetSource(page, placement);
  try {
    const shown = await serverApi<PluginShown>(viewIn(source, language, timeZone));
    if (!shown.view.title && !shown.view.body?.length) return null;
    return <LazyPluginView shown={shown} source={source} {...(placement.grows ? {} : { height: heightOf(size) })} widget />;
  } catch (failure) {
    if (failure instanceof ApiError && failure.status === 404) return standIn;
    throw failure;
  }
}
