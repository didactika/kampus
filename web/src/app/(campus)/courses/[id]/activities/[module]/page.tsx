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

/**
 * An activity of a course as the person has it: what is the same for every type around it, and inside what its type
 * shows, or what they still need when they may not open it yet.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../api/server";
import type { CourseModule } from "../../../../../../api/types";
import { ActivityFrame } from "../../../../../../features/course/activity/ActivityFrame";
import { activityData, namesFor } from "../../../../../../features/course/activity/activity-data";
import { MATERIALS } from "../../../../../../features/course/activity/materials";
import { NoteView } from "../../../../../../features/course/activity/NoteView";
import { renderActivity } from "../../../../../../features/course/activity/render-activity";
import { RequirementList } from "../../../../../../features/course/activity/RequirementList";
import { signedInAccount } from "../../../../../../features/session/current-account";
import { requestI18n } from "../../../../../../i18n/server";
import { ACTIVITIES } from "../../../../../../plugins/activities.generated";

/** The props of the page of an activity. */
interface ActivityPageProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
}

/** The title of the page: the title of the activity. */
export async function generateMetadata({ params }: ActivityPageProps): Promise<Metadata> {
  const { module } = await params;
  return { title: (await optional<CourseModule | null>(`/activities/course-modules/${module}`, null))?.title ?? "" };
}

/** An activity as the person sees it. */
export default async function ActivityPage({ params }: ActivityPageProps) {
  const { id, module } = await params;
  const [account, { t, language }] = await Promise.all([signedInAccount(), requestI18n()]);
  const data = await activityData(id, module, account.id, t);
  if (!data) notFound();
  const props = { course: data.course, module: data.module, settings: data.module.settings, state: data.state, language };
  return (
    <ActivityFrame {...data.frame}>
      {data.module.available ? (
        <>
          <NoteView module={data.module.id} state={data.state} />
          {await renderActivity({ ...ACTIVITIES, ...MATERIALS }, props, t)}
        </>
      ) : (
        <RequirementList requirements={data.requirements} names={await namesFor(data)} />
      )}
    </ActivityFrame>
  );
}
