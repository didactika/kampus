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

/** Where something of a plugin is, as the API is asked for it: a widget at its place on a page, or a page of its own. */

import type { Placement } from "../../api/types";

/** What a plugin shows and where its actions are sent. */
export interface Source {
  /** The address of what it shows, without how it is read. */
  readonly view: string;
  /** The address its actions are under. */
  readonly actions: string;
  /** What goes with each action to say where it was pressed. */
  readonly at: { readonly as: "place" | "address"; readonly value: Readonly<Record<string, unknown>> };
}

/** The page some widgets are on: its kind and the scope it is of. */
export interface WidgetPage {
  readonly kind: string;
  readonly scope: string;
}

/** `widgetSource({ kind: "customise.dashboard", scope }, placement)`: a widget at its place. */
export function widgetSource(page: WidgetPage, { widget, x, y }: Pick<Placement, "widget" | "x" | "y">): Source {
  const place = { page: page.kind, scope: page.scope, x, y };
  const base = `/plugins/widgets/${encodeURIComponent(widget)}`;
  return { view: `${base}/view?${new URLSearchParams(Object.entries(place).map(([key, value]) => [key, String(value)]))}`, actions: `${base}/actions`, at: { as: "place", value: place } };
}

/** `pageSource("local_register", ["index", "2027"], "order=name")`: a page of a plugin, by what its address says after it. */
export function pageSource(component: string, path: readonly string[], query: string): Source {
  const [page = "index", ...rest] = path;
  const address = { path: rest.join("/"), query };
  const base = `/plugins/pages/${encodeURIComponent(component)}/${encodeURIComponent(page)}`;
  return { view: `${base}?${new URLSearchParams(address)}`, actions: `${base}/actions`, at: { as: "address", value: address } };
}

/** The address of what is shown, with how the person reads it. */
export const viewIn = (source: Source, language: string, timeZone: string | null): string =>
  `${source.view}&${new URLSearchParams({ language, ...(timeZone ? { time_zone: timeZone } : {}) })}`;
