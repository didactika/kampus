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

/** What happened in a course, for whoever may read it. */

import Stack from "@mui/material/Stack";
import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { ActivityLog } from "../../../../../features/admin/system/ActivityLog";
import { type Asked, logData } from "../../../../../features/admin/system/log-data";
import { courseTitle } from "../../../../../features/course/frame/course-title";
import { knownNames } from "../../../../../features/course/frame/known-names";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface LogProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Asked>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: LogProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.log");
}

/** The activity log of a course. */
export default async function LogPage({ params, searchParams }: LogProps) {
  const { id } = await params;
  const [open, { t }, asked] = await Promise.all([openCourse(id), requestI18n(), searchParams]);
  if (!open?.can.has("events.audit.view")) notFound();
  const { course } = open;
  const accounts = (await abilitiesIn(course.campus)).has("identity.account.read");
  const [log, names] = await Promise.all([logData(course.campus, course.scope, asked), accounts ? {} : knownNames(id)]);
  if (!log) notFound();
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("course.page.log")} />
      <ActivityLog campus={course.campus} scope={course.scope} accounts={accounts} names={names} {...log} />
    </Stack>
  );
}
