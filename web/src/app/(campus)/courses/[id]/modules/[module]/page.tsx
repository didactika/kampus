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

/** An activity or a material of a course, opened by a person who may see it. */

import type { Metadata } from "next";
import { notFound, redirect } from "next/navigation";

import { optional } from "../../../../../../api/server";
import type { ActivityState, CourseModule, CourseWithOwners, Section } from "../../../../../../api/types";
import { modulesOf } from "../../../../../../features/course/course-data";
import { ModulePage } from "../../../../../../features/course/module/ModulePage";
import { neighbours } from "../../../../../../features/course/module/neighbours";
import type { FileView } from "../../../../../../features/files/upload";
import { signedInAccount } from "../../../../../../features/session/current-account";

/** The props of the page. */
interface ModuleProps {
  readonly params: Promise<{ readonly id: string; readonly module: string }>;
}

/** The title of the page: the activity and its course. */
export async function generateMetadata({ params }: ModuleProps): Promise<Metadata> {
  const { id, module } = await params;
  const [course, found] = await Promise.all([optional<CourseWithOwners | null>(`/courses/courses/${id}`, null), optional<CourseModule | null>(`/activities/course-modules/${module}`, null)]);
  return { title: [found?.title, course?.full_name].filter(Boolean).join(" · ") };
}

/** An activity of a course. */
export default async function CourseModulePage({ params }: ModuleProps) {
  const { id, module: asked } = await params;
  const [, course, module, sections, progress, marks, rules] = await Promise.all([
    signedInAccount(),
    optional<CourseWithOwners | null>(`/courses/courses/${id}`, null),
    optional<CourseModule | null>(`/activities/course-modules/${asked}`, null),
    optional<Section[]>(`/courses/courses/${id}/sections`, []),
    optional<ActivityState[]>(`/progress/courses/${id}/my-progress`, []),
    optional<{ readonly course_module: string; readonly marked: boolean }[]>(`/progress/courses/${id}/my-marks`, []),
    optional<{ readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []),
  ]);
  if (course && !course.enters) redirect(`/courses/${id}`);
  const section = sections.find((s) => s.id === module?.section);
  if (!course || !module || !section) notFound();
  const [lists, attached] = await Promise.all([modulesOf(id, sections), module.available && module.type === "activities.file" ? optional<{ readonly file: string } | null>(`/activities/course-modules/${module.id}/file`, null) : null]);
  const file = attached ? await optional<FileView | null>(`/files/files/${attached.file}`, null) : null;
  return (
    <ModulePage
      course={{ id, full_name: course.full_name }}
      section={section.title}
      module={module}
      file={file}
      state={rules.some((r) => r.course_module === module.id) ? (progress.find((p) => p.course_module === module.id)?.state ?? "not_started") : undefined}
      mark={marks.find((m) => m.course_module === module.id)}
      {...neighbours(lists.flat(), module.id)}
    />
  );
}
