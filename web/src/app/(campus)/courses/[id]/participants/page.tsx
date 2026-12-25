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


/** The participants of a course, for whoever reads them: the people, the ways in, the requests and the groups. */

import type { Metadata } from "next";
import { notFound, redirect } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { CourseWithOwners, RoleView, ViewAsRole } from "../../../../../api/types";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { roleName } from "../../../../../features/admin/roles/words";
import { ParticipantsView } from "../../../../../features/course/participants/ParticipantsView";
import { type GroupSetView, type GroupView, EVERYONE, type InstanceView, PARTICIPANT_TABS, peopleAddress, type PeoplePage, type RequestView } from "../../../../../features/course/participants/types";
import { signedInAccount } from "../../../../../features/session/current-account";
import { askedOf } from "../../../../../features/lists/address";
import { TABLE_SIZE } from "../../../../../features/lists/pages";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface ParticipantsProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ParticipantsProps): Promise<Metadata> {
  const { t } = await requestI18n();
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${(await params).id}`, null);
  return { title: `${t("participants.title")} · ${course?.full_name ?? ""}` };
}

/** The participants of a course. */
export default async function ParticipantsPage({ params, searchParams }: ParticipantsProps) {
  const { id } = await params;
  const asked = await searchParams;
  const tab = PARTICIPANT_TABS.find((value) => value === asked["tab"]) ?? "people";
  const campus = (await signedInAccount()).campus;
  const { t } = await requestI18n();
  // The tabs that list nobody only ask whether the person may read the participants, and how many there are.
  const address = peopleAddress(id, tab === "people" ? askedOf(EVERYONE, asked) : EVERYONE)(tab === "people" || tab === "groups" ? TABLE_SIZE : 1);
  const [open, page] = await Promise.all([openCourse(id), optional<PeoplePage | null>(address, null)]);
  if (!open || page === null) notFound();
  const { course, can } = open;
  // A campus or a course that works without groups shows none of them.
  const { enabled: grouped } = await optional<{ readonly enabled: boolean }>(`/customise/scopes/${course.scope}/flags/courses.groups`, { enabled: true });
  if (tab === "groups" && !grouped) redirect(`/courses/${id}/participants`);
  const [instances, requests, groups, sets, roles, systemGroups, viewable] = await Promise.all([
    optional<InstanceView[]>(`/enrol/courses/${id}/enrolment-instances`, []),
    optional<RequestView[]>(`/enrol/courses/${id}/enrolment-requests`, []),
    tab === "groups" ? optional<{ readonly id: string; readonly name: string; readonly code: string | null }[]>(`/courses/courses/${id}/groups`, []) : Promise.resolve([]),
    tab === "groups" ? optional<GroupSetView[]>(`/courses/courses/${id}/group-sets`, []) : Promise.resolve([] as GroupSetView[]),
    tab === "methods" ? optional<RoleView[]>(`/access/scopes/${course.scope}/roles`, []) : Promise.resolve([] as RoleView[]),
    tab === "methods" ? optional<{ readonly id: string; readonly name: string }[]>(`/users/scopes/${campus}/system-groups`, []) : Promise.resolve([]),
    tab === "people" ? optional<ViewAsRole[]>(`/access/scopes/${course.scope}/view-as`, []) : Promise.resolve([] as ViewAsRole[]),
  ]);
  const members = await Promise.all(groups.map((g) => optional<GroupView["members"]>(`/courses/groups/${g.id}/members`, [])));
  return (
    <ParticipantsView
      campus={campus}
      course={{ id, scope: course.scope, full_name: course.full_name }}
      tab={tab}
      tabs={PARTICIPANT_TABS.filter((value) => grouped || value !== "groups")}
      people={{ address, page }}
      instances={instances}
      viewable={viewable}
      visits={can.has("activities.visits.view")}
      requests={requests}
      groups={groups.map((g, i) => ({ ...g, members: members[i] ?? [] }))}
      sets={sets}
      // The role of a learner comes first, as the role most ways in give.
      roles={roles
        .filter((r) => r.kinds.includes("course"))
        .sort((a, b) => Number(b.template === "learner") - Number(a.template === "learner"))
        .map((r) => ({ id: r.id, name: roleName(t, r) }))}
      systemGroups={systemGroups.map((g) => ({ id: g.id, name: g.name }))}
    />
  );
}
