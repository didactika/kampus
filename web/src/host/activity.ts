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

/** What the view of a type of activity receives, and what its plugin gives the client. */

import type { ReactNode } from "react";

import type { ActivityState, CourseModule, CourseWithOwners } from "../api/types";

/**
 * What the view of an activity receives: the course, its course module with the settings its type keeps, the state of
 * the person on it, and the language of the reader. The page around it has its title, its dates, its completion and
 * the way to the other activities; a person who may not open it yet never reaches it.
 */
export interface ActivityProps {
  readonly course: CourseWithOwners;
  readonly module: CourseModule;
  /** What the type keeps for it, by key: those its declaration names. */
  readonly settings: Readonly<Record<string, unknown>>;
  /** The state of the person on it; none when nothing is known of it. */
  readonly state: ActivityState["state"] | null;
  readonly language: string;
}

/** A type of activity as its plugin gives it to the web client: the code of its declaration and how it renders. */
export interface ActivityPlugin {
  /** The name of the plugin, `activity_<name>`, which is the code of the type. */
  readonly code: string;
  /** Its view: a server component, which may hold client components. */
  readonly render: (props: ActivityProps) => ReactNode | Promise<ReactNode>;
}
