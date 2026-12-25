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
import { notFound, redirect } from "next/navigation";

import { optional } from "../../../../../../../api/server";
import type { CourseModule } from "../../../../../../../api/types";
import { ActivityFrame } from "../../../../../../../features/course/activity/ActivityFrame";
import { namesFor } from "../../../../../../../features/course/activity/activity-data";
import { NoteView } from "../../../../../../../features/course/activity/NoteView";
import { openActivity, TYPES } from "../../../../../../../features/course/activity/open-activity";
import { renderActivity } from "../../../../../../../features/course/activity/render-activity";
import { RequirementList } from "../../../../../../../features/course/activity/RequirementList";
import { isInline } from "../../../../../../../features/course/inline";
import { requestI18n } from "../../../../../../../i18n/server";

/** The props of the page of an activity. */
interface ActivityViewProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page: the title of the activity. */
export async function generateMetadata({ params }: ActivityViewProps): Promise<Metadata> {
  const { module } = await params;
  return { title: (await optional<CourseModule | null>(`/activities/course-modules/${module}`, null))?.title ?? "" };
}

/** An activity as the person sees it; one read in the content of the course is found there. */
export default async function ActivityView({ params, searchParams }: ActivityViewProps) {
  const { id, module } = await params;
  const [open, { t }, asked] = await Promise.all([openActivity(id, module), requestI18n(), searchParams]);
  if (!open) notFound();
  const { data, props, frame } = open;
  if (data.module.available && isInline(data.type)) redirect(`/courses/${id}#activity-${module}`);
  return (
    <ActivityFrame {...frame}>
      {data.module.available ? (
        <>
          <NoteView module={data.module.id} state={data.state} />
          {await renderActivity(TYPES, { ...props, asked }, t)}
        </>
      ) : (
        <RequirementList requirements={data.requirements} names={await namesFor(data)} />
      )}
    </ActivityFrame>
  );
}
