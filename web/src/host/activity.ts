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

/** What the pages of a type of activity receive, and what its plugin gives the client. */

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

/** What the view and the pages of an activity receive to be shown: what it is, and what its address asks after the `?`. */
export interface ActivityPageProps extends ActivityProps {
  /** The parameters of the address, such as a search, a filter or the person shown, by name. */
  readonly asked: Readonly<Record<string, string | readonly string[] | undefined>>;
}

/**
 * A page of its own of a type of activity beside its view, such as what people handed in or its questions. The client
 * serves it at `/courses/{course}/activities/{module}/{code}`, inside the frame of the activity, and offers it as a tab
 * there, in the order the plugin gives them.
 */
export interface ActivityPage {
  /** Its part of the address, in lower case with dashes; none of `RESERVED_PAGES`. */
  readonly code: string;
  /** The key of its name in the texts of the plugin, a word or two: the text of the tab and the title of the page. */
  readonly label: string;
  /** Its icon, by name. */
  readonly icon: string;
  /** Whether the person is offered it. Who is not finds no tab and no page; the routes behind it ask again. */
  readonly offered: (props: ActivityProps) => boolean | Promise<boolean>;
  /** What it shows: a server component, which may hold client components. It draws no title of its own. */
  readonly render: (props: ActivityPageProps) => ReactNode | Promise<ReactNode>;
}

/** The pages every activity has from the client, whose addresses no plugin takes. */
export const RESERVED_PAGES: readonly string[] = ["settings", "permissions", "exceptions", "history"];

/** A type of activity as its plugin gives it to the web client: the code of its declaration and how it renders. */
export interface ActivityPlugin {
  /** The name of the plugin, `activity_<name>`, which is the code of the type. */
  readonly code: string;
  /** Its view: a server component, which may hold client components, and shows what its address asks for. */
  readonly render: (props: ActivityPageProps) => ReactNode | Promise<ReactNode>;
  /** Its other pages, in the order of their tabs. */
  readonly pages?: readonly ActivityPage[];
}

/** `activityHref(course.id, module.id, "submissions")`: the address of an activity, or of a page of its own. */
export function activityHref(course: string, module: string, page?: string): string {
  return `/courses/${course}/activities/${module}${page ? `/${page}` : ""}`;
}
