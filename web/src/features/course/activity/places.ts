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

/** The pages of an activity as its frame offers them: the tabs, and those of its menu, each to whoever may use it. */

import type { ActivityPage } from "../../../host/activity";
import type { CoursePlace } from "../frame/tabs";

/** What an exception may change of an activity for someone: its dates, its time and its attempts. */
export const LIMITS = ["opens_at", "due_at", "cutoff_at", "closes_at", "time_limit_seconds", "attempts"] as const;

/** One of them. */
export type Limit = (typeof LIMITS)[number];

/** `limitsOf(module.settings)`: what an activity limits; a time or a number of attempts of zero limits nothing, and one
 * with a due date that may say until when it accepts work limits that too, for whoever has it said for them. */
export function limitsOf(settings: Readonly<Record<string, unknown>>): readonly Limit[] {
  const has = (key: Limit) => (key === "time_limit_seconds" || key === "attempts" ? Number(settings[key]) > 0 : typeof settings[key] === "string" && settings[key] !== "");
  const dated = has("due_at") && "cutoff_at" in settings;
  return LIMITS.filter((key) => has(key) || (key === "cutoff_at" && dated));
}

/** What the pages of an activity depend on. */
export interface PlacesOf {
  /** What its type declares it does. */
  readonly features: readonly string[];
  readonly settings: Readonly<Record<string, unknown>>;
  /** What the person may do in it. */
  readonly can: ReadonlySet<string>;
  /** Whether it has a grade record. */
  readonly graded: boolean;
  /** The pages of its own its type offers the person. */
  readonly pages: readonly Pick<ActivityPage, "code" | "label" | "icon">[];
  /** The icon of its type. */
  readonly icon: string;
}

/** The pages of an activity a person is offered. */
export interface ActivityPlaces {
  readonly tabs: readonly CoursePlace[];
  readonly more: readonly CoursePlace[];
}

/** `activityPlaces({ features, settings, can, graded, pages, icon })`: the tabs and the menu of an activity. */
export function activityPlaces({ features, settings, can, graded, pages, icon }: PlacesOf): ActivityPlaces {
  const when = (offered: boolean, place: CoursePlace) => (offered ? [place] : []);
  return {
    tabs: [
      { id: "", label: "activity.page.itself", icon },
      ...pages.map(({ code, label, icon: own }) => ({ id: code, label, icon: own })),
      ...when(can.has("activities.module.manage"), { id: "settings", label: "course.page.settings", icon: "settings" }),
    ],
    more: [
      ...when(can.has("access.review") && can.has("access.override.update"), { id: "permissions", label: "builder.permissions", icon: "shield_person" }),
      ...when(can.has("activities.exception.manage") && features.includes("exceptions") && limitsOf(settings).length > 0, { id: "exceptions", label: "activity.page.exceptions", icon: "schedule" }),
      ...when(can.has("records.view_all") && graded, { id: "history", label: "activity.page.history", icon: "grading" }),
    ],
  };
}

/** Whether an activity offers a page to the person. */
export const offers = ({ tabs, more }: ActivityPlaces, page: string): boolean => [...tabs, ...more].some(({ id }) => id === page);
