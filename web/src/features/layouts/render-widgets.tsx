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

/**
 * The widgets of a page rendered on the server for the person, all at once. A widget no plugin of this build brings is
 * left out, and one that fails says so in its place, so a page never breaks for one of its widgets.
 */

import { unstable_rethrow } from "next/navigation";

import type { Placement } from "../../api/types";
import type { PageContext } from "../../host/widget";
import { WIDGETS } from "../../plugins/widgets.generated";
import type { PlacedWidget } from "./arrangement";
import { WidgetBoundary, WidgetFailed } from "./WidgetBoundary";

/** What a widget with nothing to show for the person shows, told apart from one still to be rendered. */
const NOTHING = <></>;

/** `await renderWidgets(placements, { campus }, "es")` */
export function renderWidgets(placements: readonly Placement[], context: PageContext, language: string): Promise<PlacedWidget[]> {
  return Promise.all(
    placements.map(async (placement) => {
      const plugin = WIDGETS[placement.widget];
      if (!plugin) return { placement, node: NOTHING };
      try {
        const node = await plugin.render({ settings: placement.settings, context, size: { w: placement.w, h: placement.h }, language });
        return { placement, node: node ? <WidgetBoundary>{node}</WidgetBoundary> : NOTHING };
      } catch (failure) {
        unstable_rethrow(failure);
        console.error(`the widget ${placement.widget} failed`, failure);
        return { placement, node: <WidgetFailed /> };
      }
    }),
  );
}
