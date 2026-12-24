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

/** Every activity and material of a course by its type, for whoever enters it. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { ActivityState, Section } from "../../../../../api/types";
import { ActivityIndex } from "../../../../../features/course/activity/ActivityIndex";
import { typeIcon, typeName } from "../../../../../features/course/builder/types";
import { listed, modulesOf, typesOf } from "../../../../../features/course/course-data";
import { courseTitle } from "../../../../../features/course/frame/course-title";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { withPage } from "../../../../../features/course/inline";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface ActivitiesProps {
  readonly params: Promise<{ readonly id: string }>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ActivitiesProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.activities");
}

/** The activities of a course. */
export default async function ActivitiesPage({ params }: ActivitiesProps) {
  const { id } = await params;
  const [open, { t }] = await Promise.all([openCourse(id), requestI18n()]);
  if (!open?.course.enters) notFound();
  const sections = await optional<Section[]>(`/courses/courses/${id}/sections`, []);
  const [found, types, states, rules] = await Promise.all([
    modulesOf(id, sections),
    typesOf(),
    optional<ActivityState[] | null>(`/progress/courses/${id}/my-progress`, null),
    optional<{ readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []),
  ]);
  const all = withPage(types, found);
  // Whoever builds the course finds here those kept out of its page too.
  const lists = open.can.has("activities.module.manage") ? all : listed(all);
  const counted = new Set(rules.map((rule) => rule.course_module));
  const stateOf = new Map(states?.map((state) => [state.course_module, state.state as string]));
  const items = lists.flatMap((modules, at) =>
    modules.map((module) => ({
      id: module.id,
      title: module.title,
      type: module.type,
      available: module.available,
      hidden: module.visibility.mode === "hidden",
      section: sections[at]?.title ?? t("course.untitled", { n: at + 1 }),
      state: states && counted.has(module.id) ? (stateOf.get(module.id) ?? "not_started") : null,
    })),
  );
  const groups = [...new Set(items.map((item) => item.type))]
    .map((code) => ({ code, type: types.find((one) => one.code === code) }))
    .map(({ code, type }) => ({ code, name: typeName(t, type), icon: typeIcon(type), items: items.filter((item) => item.type === code) }))
    .sort((a, b) => a.name.localeCompare(b.name));
  return <ActivityIndex course={id} groups={groups} />;
}
