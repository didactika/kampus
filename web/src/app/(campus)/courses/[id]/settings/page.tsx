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

/** The settings of a course, for whoever may change it: its details, and what the modules let it set for itself. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { ScopeSetting } from "../../../../../api/types";
import { statesFor } from "../../../../../features/admin/courses/words";
import type { Reference } from "../../../../../features/admin/ReferencesEditor";
import { courseTitle } from "../../../../../features/course/frame/course-title";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { CourseDetails, type FieldValue } from "../../../../../features/course/settings/CourseDetails";
import { SETTINGS_TABS } from "../../../../../features/course/settings/tabs";
import { signedInAccount } from "../../../../../features/session/current-account";
import INSTALLED from "../../../../../plugins/installed.generated.json";

/** The props of the page. */
interface SettingsProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: SettingsProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.settings");
}

/** The settings of a course. */
export default async function SettingsPage({ params, searchParams }: SettingsProps) {
  const { id } = await params;
  const asked = (await searchParams)["tab"];
  const [open, account] = await Promise.all([openCourse(id), signedInAccount()]);
  if (!open?.can.has("courses.course.update")) notFound();
  const { course, can } = open;
  const settings = await optional<ScopeSetting[]>(`/settings/scopes/${course.scope}`, []);
  const tab = settings.length ? (SETTINGS_TABS.find((value) => value === asked) ?? "details") : "details";
  const [fields, references] = await Promise.all([
    tab === "details" && can.has("customise.field.edit") ? optional<FieldValue[]>(`/courses/courses/${id}/fields`, []) : [],
    tab === "details" ? optional<Reference[]>(`/courses/courses/${id}/references`, []) : [],
  ]);
  return <CourseDetails campus={course.campus} course={course} states={statesFor(course.state, can, course.owners.includes(account.id))} fields={fields} references={references} tab={tab} settings={settings} installed={INSTALLED} />;
}
