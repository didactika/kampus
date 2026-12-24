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

/** What every page of an activity reads first, on the server: the activity as the person has it, and the pages of its own it offers them. */

import { ACTIVITIES } from "../../../plugins/activities.generated";
import type { ActivityPage, ActivityPlugin, ActivityProps } from "../../../host/activity";
import { requestI18n } from "../../../i18n/server";
import { signedInAccount } from "../../session/current-account";
import { activityData, type ActivityData } from "./activity-data";
import { MATERIALS } from "./materials";
import { pagesOf } from "./render-activity";

/** Every type of activity of the build, those of the core and those of its plugins. */
export const TYPES: Readonly<Record<string, ActivityPlugin>> = { ...ACTIVITIES, ...MATERIALS };

/** An activity a person opens. */
export interface OpenActivity {
  readonly data: ActivityData;
  /** What its type receives. */
  readonly props: ActivityProps;
  /** The pages of its own it offers the person; none until they may open it. */
  readonly pages: readonly ActivityPage[];
}

/** `await openActivity(course, module)`: none when the person does not see it, or it is of another course. */
export async function openActivity(course: string, module: string): Promise<OpenActivity | null> {
  const [account, { t, language }] = await Promise.all([signedInAccount(), requestI18n()]);
  const data = await activityData(course, module, account.id, t);
  if (!data) return null;
  const props = { course: data.course, module: data.module, settings: data.module.settings, state: data.state, language };
  return { data, props, pages: data.module.available ? await pagesOf(TYPES, props) : [] };
}
