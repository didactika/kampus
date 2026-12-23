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

/**
 * The widgets of a page, each rendered by its plugin on the server. One that fails, now or while its parts arrive,
 * shows that it could not be loaded in its place; the page and the other widgets stay.
 */

import Skeleton from "@mui/material/Skeleton";
import { unstable_rethrow } from "next/navigation";
import { Suspense } from "react";

import type { Placement } from "../../api/types";
import { heightOf, type PageContext, type WidgetPlugin } from "../../host/widget";
import type { PlacedWidget } from "./arrangement";
import { WidgetBoundary, WidgetFailed } from "./WidgetBoundary";

/** What a widget with nothing to show for the person shows, told apart from one still to be rendered. */
const NOTHING = <></>;

/**
 * Renders the placements of a page with the plugins of a registry; one of a widget no plugin renders shows nothing.
 * `row` is the height in pixels of a row of the page, which a widget is told with its size.
 */
export async function renderWidgets(
  registry: Readonly<Record<string, WidgetPlugin>>,
  placements: readonly Placement[],
  context: PageContext,
  language: string,
  row: number,
): Promise<PlacedWidget[]> {
  return Promise.all(
    placements.map(async (placement) => {
      const plugin = registry[placement.widget];
      if (!plugin) return { placement, node: NOTHING };
      const size = { w: placement.w, h: placement.h, row };
      try {
        const node = await plugin.render({ settings: placement.settings, context, size, language });
        if (!node) return { placement, node: NOTHING };
        return {
          placement,
          node: (
            <WidgetBoundary>
              <Suspense fallback={<Skeleton variant="rounded" height={heightOf(size)} animation="wave" />}>{node}</Suspense>
            </WidgetBoundary>
          ),
        };
      } catch (failure) {
        unstable_rethrow(failure);
        console.error(`the widget ${placement.widget} failed`, failure);
        return { placement, node: <WidgetFailed /> };
      }
    }),
  );
}
