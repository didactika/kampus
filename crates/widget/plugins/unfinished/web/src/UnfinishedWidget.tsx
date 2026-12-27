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
// @package   @kampus/widget-unfinished
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** What the person has left to do: in the course on its page, and in the courses they have in progress on their home. */

import { coursesInProgress, iconsOf, number, optional, typesOf, type WidgetProps } from "@kampus/web/host";
import type { Schema } from "@kampus/sdk";

import { UnfinishedCard } from "./UnfinishedCard";

/** The activities the person has not done yet, those due first, up to the limit it sets. */
export async function UnfinishedWidget({ settings, context, language }: WidgetProps) {
  const here = context.course;
  if (here && !here.course.enters) return null;
  const theirs = here ? [] : await coursesInProgress(context.campus, language);
  const courses = here ? [here.course] : theirs;
  const asked = new URLSearchParams([...courses.map(({ id }) => ["course", id]), ["limit", String(number(settings, "limit", 5))]]);
  const nothing: Schema<"Unfinished"> = { activities: [], total: 0 };
  const [left, icons] = await Promise.all([courses.length ? optional(`/progress/unfinished?${asked}`, nothing) : nothing, here ? here.icons : typesOf().then(iconsOf)]);
  return <UnfinishedCard left={left} icons={icons} {...(here ? {} : { places: Object.fromEntries(theirs.map(({ id, title }) => [id, title])) })} />;
}
