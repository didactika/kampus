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

/** The exceptions of an activity, for whoever manages them, when it limits something they may change. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../../api/server";
import { ActivityFrame } from "../../../../../../../../features/course/activity/ActivityFrame";
import type { Exception } from "../../../../../../../../features/course/activity/exceptions";
import { ExceptionsView } from "../../../../../../../../features/course/activity/ExceptionsView";
import { openActivity } from "../../../../../../../../features/course/activity/open-activity";
import { activityTitle } from "../../../../../../../../features/course/activity/activity-title";
import { limitsOf, offers } from "../../../../../../../../features/course/activity/places";
import { knownNames } from "../../../../../../../../features/course/frame/known-names";

/** The props of the page. */
interface ExceptionsPageProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
}

/** The title of the page, in the language of the request. */
export const generateMetadata = async ({ params }: ExceptionsPageProps): Promise<Metadata> => activityTitle((await params).module, "activity.page.exceptions");

/** The exceptions of an activity. */
export default async function ExceptionsPage({ params }: ExceptionsPageProps) {
  const { id, module } = await params;
  const open = await openActivity(id, module);
  if (!open || !offers(open.frame.places, "exceptions")) notFound();
  const [exceptions, groups, names] = await Promise.all([
    optional<Exception[]>(`/activities/course-modules/${module}/exceptions`, []),
    optional<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${id}/groups`, []),
    knownNames(id),
  ]);
  return (
    <ActivityFrame {...open.frame} page="exceptions">
      <ExceptionsView course={id} module={module} limits={limitsOf(open.data.module.settings as Readonly<Record<string, unknown>>)} exceptions={exceptions} groups={groups.map((group) => ({ id: group.id, name: group.name }))} names={names} />
    </ActivityFrame>
  );
}
