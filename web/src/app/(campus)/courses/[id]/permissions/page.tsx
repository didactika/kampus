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

/** The roles given in a course and the permissions changed there, for whoever reviews its access. */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { GrantView } from "../../../../../api/types";
import { accountsById, NOBODY } from "../../../../../features/admin/people/by-id";
import { overridesData } from "../../../../../features/admin/roles/overrides-data";
import { ScopeGrants } from "../../../../../features/admin/roles/ScopeGrants";
import { ScopeOverrides } from "../../../../../features/admin/roles/ScopeOverrides";
import { courseTitle } from "../../../../../features/course/frame/course-title";
import { knownNames } from "../../../../../features/course/frame/known-names";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { courseHref } from "../../../../../features/course/frame/tabs";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { PageHeader } from "../../../../../features/shell/PageHeader";
import { PageTabs } from "../../../../../features/shell/PageTabs";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface PermissionsProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: PermissionsProps): Promise<Metadata> {
  return courseTitle((await params).id, "course.page.permissions");
}

/** The roles and the permissions of a course. */
export default async function PermissionsPage({ params, searchParams }: PermissionsProps) {
  const { id } = await params;
  const [open, { t }, asked] = await Promise.all([openCourse(id), requestI18n(), searchParams]);
  if (!open?.can.has("access.review")) notFound();
  const { course, can } = open;
  const changes = can.has("access.override.update");
  const tab = changes && asked["tab"] === "permissions" ? "permissions" : "roles";
  const data = await overridesData(course.scope, "course");
  const grants = tab === "roles" ? await optional<GrantView[]>(`/access/scopes/${course.scope}/grants`, []) : [];
  const accounts = (await abilitiesIn(course.campus)).has("identity.account.read");
  const [people, names] = await Promise.all([
    accounts ? accountsById(course.campus, grants.map((grant) => grant.principal), (address) => optional(address, NOBODY)) : new Map(),
    accounts || !grants.length ? {} : knownNames(id),
  ]);
  return (
    <>
      <PageHeader title={t("course.page.permissions")} />
      {changes ? <PageTabs base={courseHref(id, "permissions")} tab={tab} label={t("course.page.permissions")} tabs={[{ id: "roles", label: t("admin.scope.tab.roles"), icon: "shield_person" }, { id: "permissions", label: t("admin.scope.tab.permissions"), icon: "tune" }]} /> : null}
      <div style={{ marginBlockStart: 24 }}>
        {tab === "roles" ? (
          <ScopeGrants campus={course.campus} scope={course.scope} kind="course" grants={grants} roles={data.roles} people={Object.fromEntries(people)} names={names} gives={accounts && can.has("access.grant.create")} takes={can.has("access.grant.delete")} />
        ) : (
          <ScopeOverrides scope={course.scope} {...data} />
        )}
      </div>
    </>
  );
}
