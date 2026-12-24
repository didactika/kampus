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
 * The permissions a section or an activity of a course changes for a role, there and below, for whoever may change them.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../../../api/server";
import type { CourseModule, CourseWithOwners, Section } from "../../../../../../../api/types";
import { overridesData } from "../../../../../../../features/admin/roles/overrides-data";
import { ScopeOverrides } from "../../../../../../../features/admin/roles/ScopeOverrides";
import { abilitiesIn } from "../../../../../../../features/session/abilities";
import { PageHeader } from "../../../../../../../features/shell/PageHeader";
import { requestI18n } from "../../../../../../../i18n/server";

/** The props of the page: `item` is a section or an activity of the course. */
interface PermissionsProps {
  readonly params: Promise<{ readonly id: string; readonly item: string }>;
}

/** The section or the activity asked for, when it is of the course and the person sees it. */
async function placeOf(id: string, item: string) {
  const [course, sections] = await Promise.all([optional<CourseWithOwners | null>(`/courses/courses/${id}`, null), optional<Section[]>(`/courses/courses/${id}/sections`, [])]);
  if (!course) return null;
  const section = sections.find((one) => one.id === item);
  if (section) return { kind: "section", scope: section.scope, title: section.title } as const;
  const module = await optional<CourseModule | null>(`/activities/course-modules/${item}`, null);
  return module && sections.some((one) => one.id === module.section) ? ({ kind: "activity", scope: module.scope, title: module.title } as const) : null;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: PermissionsProps): Promise<Metadata> {
  const { id, item } = await params;
  const [{ t }, place] = await Promise.all([requestI18n(), placeOf(id, item)]);
  return { title: `${t("builder.permissions")} · ${place?.title ?? t("builder.section.untitled")}` };
}

/** The permissions changed in a section or an activity. */
export default async function PermissionsPage({ params }: PermissionsProps) {
  const { id, item } = await params;
  const [{ t }, place] = await Promise.all([requestI18n(), placeOf(id, item)]);
  if (!place) notFound();
  const [can, data] = await Promise.all([abilitiesIn(place.scope), overridesData(place.scope, place.kind)]);
  if (!can.has("access.review") || !can.has("access.override.update")) notFound();
  return (
    <>
      <PageHeader title={t("builder.permissions")} lead={place.title ?? t("builder.section.untitled")} back={{ href: `/courses/${id}/content`, label: t("builder.title") }} />
      <ScopeOverrides scope={place.scope} {...data} />
    </>
  );
}
