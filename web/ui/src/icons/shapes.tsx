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
// @package   web/ui
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

"use client";

/**
 * Icons that come as a shape and not as code: those of the plugins a campus installed, which other people drew. Only the
 * box and the paths of a shape are drawn, so whatever a file held beside them never reaches the page.
 */

import { createContext, useContext, type ReactNode } from "react";

/** The shape of an icon: its box, four numbers, and its paths. */
export interface IconShape {
  readonly view_box: string;
  readonly path: string;
}

/** The shapes by the name of their icon. */
export type IconShapes = Readonly<Record<string, IconShape>>;

/** No shapes. */
const NONE: IconShapes = {};

const ShapesContext = createContext<IconShapes>(NONE);

/** `<IconShapesProvider shapes={{ widget_board: { view_box: "0 0 24 24", path: "M…" } }}>`: gives everything inside more icons by name. */
export function IconShapesProvider({ shapes, children }: { readonly shapes: IconShapes; readonly children: ReactNode }) {
  return <ShapesContext.Provider value={shapes}>{children}</ShapesContext.Provider>;
}

/** The shapes of the page, by name. */
export function useIconShapes(): IconShapes {
  return useContext(ShapesContext);
}
