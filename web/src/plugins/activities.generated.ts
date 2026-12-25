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

/** The activity plugins of this build, by code. Written by `scripts/collect-plugins.ts`; do not edit. */

import type { ActivityPlugin } from "../host";
import { activity as activity_assignment } from "@kampus/activity-assignment";
import { activity as activity_choice } from "@kampus/activity-choice";
import { activity as activity_folder } from "@kampus/activity-folder";
import { activity as activity_forum } from "@kampus/activity-forum";
import { activity as activity_label } from "@kampus/activity-label";
import { activity as activity_link } from "@kampus/activity-link";
import { activity as activity_survey } from "@kampus/activity-survey";

/** Every type of activity a plugin shows; the page of one that is not here says so. */
export const ACTIVITIES: Readonly<Record<string, ActivityPlugin>> = {
  [activity_assignment.code]: activity_assignment,
  [activity_choice.code]: activity_choice,
  [activity_folder.code]: activity_folder,
  [activity_forum.code]: activity_forum,
  [activity_label.code]: activity_label,
  [activity_link.code]: activity_link,
  [activity_survey.code]: activity_survey,
};
