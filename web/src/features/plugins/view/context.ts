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

/** What the elements of a view need of the view they are in: its images, and how one of its actions is called. */

import { createContext, useContext } from "react";

import type { Schema } from "@kampus/sdk";

/** An element of a view. */
export type ViewElement = Schema<"ViewElement">;
/** An action of a view, with what it receives. */
export type ViewPress = Schema<"ViewPress">;

/** What a view gives its elements. */
export interface ViewActions {
  /** The links to its images, by file. */
  readonly images: Readonly<Record<string, string>>;
  /** Whether an action is running, when no other may start. */
  readonly busy: boolean;
  /** The control that started it. */
  readonly pressed: string | null;
  /** Whether nothing may be done, such as while the page is seen as another role. */
  readonly disabled: boolean;
  /** What the plugin said is wrong with each field, by its name. */
  readonly problems: Readonly<Record<string, string>>;
  /** Forgets what is wrong with a field. */
  readonly forget: (field?: string) => void;
  /** Calls an action for a control. */
  readonly press: (press: ViewPress, by: string) => Promise<void>;
}

/** The view around an element. */
export const ViewContext = createContext<ViewActions | null>(null);

/** The view an element is in. */
export function useView(): ViewActions {
  const view = useContext(ViewContext);
  if (!view) throw new Error("an element needs a view around it");
  return view;
}
