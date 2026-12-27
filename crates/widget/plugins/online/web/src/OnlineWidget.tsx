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
// @package   @kampus/widget-online
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** Who is in the course of the page now, for whoever may see the people of the course. */

import { number, optional, type WidgetProps } from "@kampus/web/host";
import type { Schema } from "@kampus/sdk";

import { OnlineCard } from "./OnlineCard";

/** The first people online, up to the limit it sets; nothing for whoever does not see the people of the course. */
export async function OnlineWidget({ settings, context }: WidgetProps) {
  const course = context.course?.course;
  if (!course?.enters) return null;
  const online = await optional<Schema<"Online"> | null>(`/activities/courses/${course.id}/online?limit=${number(settings, "limit", 10)}`, null);
  return online ? <OnlineCard online={online} /> : null;
}
