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
// @package   @kampus/widget-welcome
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * The figures of the welcome. Whoever takes part in a course sees their own: the courses that go on now, the dates
 * ahead and what they have not read. Whoever takes part in none sees how much the catalogue holds for them.
 */

/** One figure, with the text that names it and the page it leads to. */
export interface Figure {
  readonly icon: string;
  readonly label: string;
  readonly value: number;
  readonly href?: string;
}

/** What is known of the person; unread is null for who has no notifications. */
export type Known = { readonly unread: number | null } & ({ readonly inProgress: number; readonly dates: number } | { readonly catalogue: { readonly courses: number; readonly categories: number | null } });

/** The figures to show of what is known. */
export function figuresOf(known: Known): Figure[] {
  const unread: Figure[] = known.unread === null ? [] : [{ icon: "notifications", label: "stats.unread", value: known.unread, href: "/notifications" }];
  if ("catalogue" in known) {
    const { courses, categories } = known.catalogue;
    return [{ icon: "school", label: "stats.courses", value: courses, href: "/courses" }, ...(categories === null ? [] : [{ icon: "category", label: "stats.categories", value: categories }]), ...unread];
  }
  return [{ icon: "school", label: "stats.inprogress", value: known.inProgress, href: "/my-courses?view=in_progress" }, { icon: "calendar_month", label: "card.upcoming", value: known.dates, href: "/calendar" }, ...unread];
}
