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

/** Tells what is inside the frame of a place, such as a course, that the place has a head of its own: the head of its pages is smaller. */

import { createContext, useContext, type ReactNode } from "react";

/** How the head of a page is inside a frame: `tight` when the page itself gives the room after it. */
type Frame = "none" | "tight" | "spaced";

const Framed = createContext<Frame>("none");

/** The props of `WithinFrame`. */
export interface WithinFrameProps {
  /** Whether the head of each page keeps some room after it, for pages that do not give it themselves. */
  readonly spaced?: boolean;
  readonly children: ReactNode;
}

/** `<WithinFrame>{the page}</WithinFrame>` */
export function WithinFrame({ spaced = false, children }: WithinFrameProps) {
  return <Framed.Provider value={spaced ? "spaced" : "tight"}>{children}</Framed.Provider>;
}

/** The frame of the place with a head of its own this is inside of, if any. */
export const useWithinFrame = () => useContext(Framed);
