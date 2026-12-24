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


/** The welcome of the home: a greeting in the colours of the brand with the figures of the person. */

import { catalogueCount, currentName, datesAhead, myCoursesCounts, optional, type Inbox, type WidgetProps } from "@kampus/web/host";

import { figuresOf } from "./figures";
import { Welcome } from "./Welcome";

/** The days ahead whose dates are counted, the same as the dates ahead of the home tell. */
const DAYS = 30;

/** The fewest rows that hold the figures under the greeting. */
const ROWS_FOR_FIGURES = 4;

/** The figures of a person: their courses, dates and notifications, and how much the catalogue holds for who is in no course. */
async function figuresFor(campus: string, language: string) {
  const [courses, inbox] = await Promise.all([myCoursesCounts(campus, language), optional<Inbox | null>("/notify/inbox?limit=1", null)]);
  const unread = inbox ? inbox.unread : null;
  if (courses.all + courses.put_away === 0) return figuresOf({ catalogue: await catalogueCount(campus, language), unread });
  return figuresOf({ inProgress: courses.in_progress, dates: (await datesAhead(DAYS)).total, unread });
}

/** The greeting, and the figures of the reader when the widget is tall enough. */
export async function WelcomeWidget({ settings, context, size, language }: WidgetProps) {
  // Its presentation follows its size: the greeting alone when short, with the figures of the reader when taller.
  const [name, figures] = await Promise.all([currentName(), size.h >= ROWS_FOR_FIGURES ? figuresFor(context.campus, language) : []]);
  return <Welcome name={name} heading={settings["heading"]} figures={figures} />;
}
