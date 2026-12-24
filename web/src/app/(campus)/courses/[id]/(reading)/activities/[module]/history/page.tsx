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

/** The grades the participants have in an activity: the report of the grades of the course, with the records of the activity. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../../api/server";
import type { Tree } from "../../../../../../../../api/types";
import { ActivityFrame } from "../../../../../../../../features/course/activity/ActivityFrame";
import { activityTitle } from "../../../../../../../../features/course/activity/activity-title";
import { ActivityGrades } from "../../../../../../../../features/course/activity/ActivityGrades";
import { openActivity } from "../../../../../../../../features/course/activity/open-activity";
import { offers } from "../../../../../../../../features/course/activity/places";
import { NO_RECORDS } from "../../../../../../../../features/course/course-data";
import { ordered, type ReportPage } from "../../../../../../../../features/course/grades/types";
import { GRADED, gradesAddress } from "../../../../../../../../features/course/reports";
import { askedOf } from "../../../../../../../../features/lists/address";
import { TABLE_SIZE } from "../../../../../../../../features/lists/pages";

/** The props of the page. */
interface HistoryPageProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export const generateMetadata = async ({ params }: HistoryPageProps): Promise<Metadata> => activityTitle((await params).module, "activity.page.history");

/** The grades given in an activity. */
export default async function HistoryPage({ params, searchParams }: HistoryPageProps) {
  const [{ id, module }, asked] = await Promise.all([params, searchParams]);
  const open = await openActivity(id, module);
  if (!open || !offers(open.frame.places, "history")) notFound();
  const address = gradesAddress(id, askedOf(GRADED, asked))(TABLE_SIZE);
  const [tree, page] = await Promise.all([optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS), optional<ReportPage | null>(address, null)]);
  if (!page) notFound();
  return (
    <ActivityFrame {...open.frame} page="history">
      <ActivityGrades course={id} records={ordered(tree.records, tree.categories).filter((record) => record.course_module === module)} people={{ address, page }} showing={tree} />
    </ActivityFrame>
  );
}
