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

"use client";

/** Gives the icons of some plugins to what is inside, whether or not they run, which is when the campus has their icons itself. */

import { useMemo, type ReactNode } from "react";

import { IconShapesProvider } from "@kampus/ui";

import type { PluginInfo } from "../../../api/types";
import { pluginIcon } from "./words";

/** `<PluginShapes plugins={plugins}>…</PluginShapes>` */
export function PluginShapes({ plugins, children }: { readonly plugins: readonly Pick<PluginInfo, "component" | "icon">[]; readonly children: ReactNode }) {
  const shapes = useMemo(() => Object.fromEntries(plugins.flatMap((plugin) => (plugin.icon ? [[pluginIcon(plugin), plugin.icon]] : []))), [plugins]);
  return <IconShapesProvider shapes={shapes}>{children}</IconShapesProvider>;
}
