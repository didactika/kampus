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

/** The settings of an activity, inside its own frame, for whoever manages the activities of the course. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { ActivityFrame } from "../../../../../../../../features/course/activity/ActivityFrame";
import { ActivitySettings } from "../../../../../../../../features/course/activity/ActivitySettings";
import { activityTitle } from "../../../../../../../../features/course/activity/activity-title";
import { openActivity } from "../../../../../../../../features/course/activity/open-activity";
import { offers } from "../../../../../../../../features/course/activity/places";
import { editorData } from "../../../../../../../../features/course/builder/editor-data";

/** The props of the page. */
interface ActivitySettingsPageProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
}

/** The title of the page, in the language of the request. */
export const generateMetadata = async ({ params }: ActivitySettingsPageProps): Promise<Metadata> => activityTitle((await params).module, "course.page.settings");

/** The settings of an activity. */
export default async function ActivitySettingsPage({ params }: ActivitySettingsPageProps) {
  const { id, module } = await params;
  const [open, { groups, records }] = await Promise.all([openActivity(id, module), editorData(id)]);
  if (!open || !offers(open.frame.places, "settings")) notFound();
  const { data, frame } = open;
  return (
    <ActivityFrame {...frame} page="settings">
      <ActivitySettings module={data.module} type={data.type} refer={{ modules: data.modules.flat().map(({ id: one, title }) => ({ id: one, title })), groups, records }} />
    </ActivityFrame>
  );
}
