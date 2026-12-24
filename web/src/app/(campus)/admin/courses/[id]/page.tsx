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


import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { Category, CourseWithOwners } from "../../../../../api/types";
import { CourseEditor, type FieldValue } from "../../../../../features/admin/courses/CourseEditor";
import { scopeData } from "../../../../../features/admin/courses/scope-data";
import type { Reference } from "../../../../../features/admin/ReferencesEditor";
import { scopeTabOf } from "../../../../../features/admin/courses/scope-tabs";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface CourseProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.courses")} · ${t("admin.title")}` };
}

/** A course of the campus. */
export default async function CoursePage({ params, searchParams }: CourseProps) {
  const { id } = await params;
  const asked = await searchParams;
  const tab = scopeTabOf(asked["tab"]);
  const campus = (await signedInAccount()).campus;
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  if (!course) notFound();
  const [category, fields, references, data] = await Promise.all([
    optional<Category | null>(`/courses/categories/${course.category}`, null),
    tab === "details" ? optional<FieldValue[]>(`/courses/courses/${id}/fields`, []) : Promise.resolve([] as FieldValue[]),
    tab === "details" ? optional<Reference[]>(`/courses/courses/${id}/references`, []) : Promise.resolve([] as Reference[]),
    scopeData(campus, course.scope, "course", tab, asked),
  ]);
  return <CourseEditor campus={campus} course={course} category={category?.name ?? ""} fields={fields} references={references} tab={tab} data={data} />;
}
