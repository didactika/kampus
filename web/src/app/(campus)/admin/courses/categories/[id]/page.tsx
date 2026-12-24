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


/** A category of the campus, with the roles given there, its permissions and its settings. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../api/server";
import type { Category } from "../../../../../../api/types";
import { CategoryEditor } from "../../../../../../features/admin/courses/CategoryEditor";
import { scopeData } from "../../../../../../features/admin/courses/scope-data";
import type { Reference } from "../../../../../../features/admin/ReferencesEditor";
import { scopeTabOf } from "../../../../../../features/admin/courses/scope-tabs";
import { openAdmin } from "../../../../../../features/admin/open-admin";
import { abilitiesIn } from "../../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../../features/session/current-account";
import { requestI18n } from "../../../../../../i18n/server";

/** The props of the page. */
interface CategoryProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: `${t("admin.page.courses")} · ${t("admin.title")}` };
}

/** The categories above one, top first. */
async function pathOf(category: Category): Promise<string[]> {
  const names: string[] = [];
  let parent = category.parent;
  while (parent) {
    const above = await optional<Category | null>(`/courses/categories/${parent}`, null);
    if (!above) break;
    names.unshift(above.name);
    parent = above.parent;
  }
  return names;
}

/** A category. */
export default async function CategoryPage({ params, searchParams }: CategoryProps) {
  await openAdmin("/admin/courses");
  const { id } = await params;
  const asked = await searchParams;
  const tab = scopeTabOf(asked["tab"]);
  const campus = (await signedInAccount()).campus;
  const category = await optional<Category | null>(`/courses/categories/${id}`, null);
  if (!category) notFound();
  const [path, references, data, can] = await Promise.all([
    pathOf(category),
    tab === "details" ? optional<Reference[]>(`/courses/categories/${id}/references`, []) : Promise.resolve([] as Reference[]),
    scopeData(campus, category.scope, tab, asked),
    abilitiesIn(category.scope),
  ]);
  return <CategoryEditor campus={campus} category={category} path={path} references={references} tab={tab} data={data} viewsAs={can.has("access.view_as")} />;
}
