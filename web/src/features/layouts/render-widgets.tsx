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
 * The widgets of a page rendered on the server for the person, all at once: those built with the client by their own
 * component, and the others, of the plugins the campus installed, by what the plugin answers. A widget that fails, now or
 * while its parts arrive, says so in its place, so a page never breaks for one of its widgets, and an installed one that
 * is slow arrives after the page.
 */

import Skeleton from "@mui/material/Skeleton";
import { unstable_rethrow } from "next/navigation";
import { Suspense, type ReactNode } from "react";

import type { Placement } from "../../api/types";
import { heightOf, type PageContext, type WidgetPlugin } from "../../host/widget";
import { WIDGETS } from "../../plugins/widgets.generated";
import { installedWidget } from "../plugins/InstalledWidget";
import type { PlacedWidget } from "./arrangement";
import { WidgetBoundary, WidgetFailed } from "./WidgetBoundary";

/** What a widget with nothing to show for the person shows, told apart from one still to be rendered. */
const NOTHING = <></>;

/** How long a page waits for the widgets of installed plugins, in milliseconds. */
const PATIENCE = 800;

/** What is told by a promise, or a part of the page that arrives later when it takes longer than a page waits. */
async function soon(node: Promise<ReactNode>): Promise<ReactNode> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<{ readonly late: true }>((resolve) => {
    timer = setTimeout(() => resolve({ late: true }), PATIENCE);
  });
  const first = await Promise.race([node.then((told) => ({ told })), late]);
  clearTimeout(timer);
  return "told" in first ? first.told : <Later node={node} />;
}

/** A part of the page that arrives later. */
async function Later({ node }: { readonly node: Promise<ReactNode> }) {
  return node;
}

/**
 * `await renderWidgets(placements, { campus }, "es", grid.row)`, with the plugins of this build unless others are given.
 * `row` is the height in pixels of a row of the page, which a widget is told with its size.
 */
export function renderWidgets(
  placements: readonly Placement[],
  context: PageContext,
  language: string,
  row: number,
  plugins: Readonly<Record<string, WidgetPlugin>> = WIDGETS,
): Promise<PlacedWidget[]> {
  return Promise.all(
    placements.map(async (placement) => {
      const plugin = plugins[placement.widget];
      const size = { w: placement.w, h: placement.h, row };
      try {
        const node = plugin ? await plugin.render({ settings: placement.settings, context, size, language }) : await soon(installedWidget(placement, context.page, size));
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
