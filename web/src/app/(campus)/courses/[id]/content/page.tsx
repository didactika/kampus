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
 * The editor of the content of a course, for whoever manages its course modules: the sections with their course
 * modules and the types of the build.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { CourseWithOwners, Section } from "../../../../../api/types";
import { CourseBuilder } from "../../../../../features/course/builder/CourseBuilder";
import type { ModuleType } from "../../../../../features/course/builder/types";
import { modulesOf } from "../../../../../features/course/course-data";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface ContentProps {
  readonly params: Promise<{ readonly id: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ContentProps): Promise<Metadata> {
  const { t } = await requestI18n();
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${(await params).id}`, null);
  return { title: `${t("builder.title")} · ${course?.full_name ?? ""}` };
}

/** The editor of the content of a course. */
export default async function ContentPage({ params }: ContentProps) {
  const { id } = await params;
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  if (!course) notFound();
  const can = await abilitiesIn(course.scope);
  if (!can.has("activities.module.manage")) notFound();
  const [sections, types, groups, tree] = await Promise.all([
    optional<Section[]>(`/courses/courses/${id}/sections`, []),
    optional<ModuleType[]>("/activities/types", []),
    optional<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${id}/groups`, []),
    optional<{ readonly records: readonly { readonly id: string; readonly title: string }[] }>(`/records/courses/${id}/records`, { records: [] }),
  ]);
  const lists = await modulesOf(id, sections);
  const modules = Object.fromEntries(sections.map((s, i) => [s.id, lists[i] ?? []]));
  return <CourseBuilder course={{ id, full_name: course.full_name }} sections={sections} modules={modules} types={types} groups={groups.map((g) => ({ id: g.id, name: g.name }))} records={tree.records.map((r) => ({ id: r.id, title: r.title }))} governs={can.has("access.review") && can.has("access.override.update")} />;
}
