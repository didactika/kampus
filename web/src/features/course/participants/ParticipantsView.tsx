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


"use client";

/** The participants of a course in tabs: the people, the ways into the course, the requests waiting and the groups. */

import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Link from "next/link";

import { Icon } from "@kampus/ui";

import type { ViewAsRole } from "../../../api/types";
import { useI18n } from "../../../i18n/I18nProvider";
import type { Served } from "../../lists/usePagedRead";
import { PageHeader } from "../../shell/PageHeader";
import { GroupsTab } from "./GroupsTab";
import { MethodsTab } from "./MethodsTab";
import { PeopleTab } from "./PeopleTab";
import { RequestsTab } from "./RequestsTab";
import type { GroupSetView, GroupView, InstanceView, ParticipantTab, PeoplePage, RequestView, RoleChoice } from "./types";

/** The props of `ParticipantsView`. */
export interface ParticipantsViewProps {
  readonly campus: string;
  readonly course: { readonly id: string; readonly scope: string; readonly full_name: string };
  readonly tab: ParticipantTab;
  /** The tabs there are: those of what the course works with. */
  readonly tabs: readonly ParticipantTab[];
  /** The first page of the participants the address asks for, and where the server read it. */
  readonly people: Served<PeoplePage>;
  readonly instances: readonly InstanceView[];
  /** The roles the person may see the course as, on the tab of people. */
  readonly viewable: readonly ViewAsRole[];
  readonly requests: readonly RequestView[];
  readonly groups: readonly GroupView[];
  readonly sets: readonly GroupSetView[];
  readonly roles: readonly RoleChoice[];
  readonly systemGroups: readonly { readonly id: string; readonly name: string }[];
}

/** The icon of each tab. */
const ICONS: Readonly<Record<ParticipantTab, string>> = { people: "groups", methods: "login", requests: "mark_email_unread", groups: "workspaces" };

/** `<ParticipantsView campus={campus} course={course} tab="people" … />` */
export function ParticipantsView({ campus, course, tab, tabs, people, instances, viewable, requests, groups, sets, roles, systemGroups }: ParticipantsViewProps) {
  const { t } = useI18n();
  const base = `/courses/${course.id}/participants`;
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("participants.title")} lead={course.full_name} meta={t("participants.count", { n: people.page.people })} back={{ href: `/courses/${course.id}`, label: t("builder.back") }} />
      <Tabs value={tab} variant="scrollable" allowScrollButtonsMobile aria-label={t("participants.title")}>
        {tabs.map((value) => (
          <Tab
            key={value}
            value={value}
            component={Link}
            href={value === "people" ? base : `${base}?tab=${value}`}
            label={value === "requests" && requests.length ? t("participants.tab.requests.count", { n: requests.length }) : t(`participants.tab.${value}`)}
            icon={<Icon name={ICONS[value]} size="small" />}
            iconPosition="start"
          />
        ))}
      </Tabs>
      {tab === "people" ? <PeopleTab campus={campus} course={course} people={people} instances={instances} viewable={viewable} /> : null}
      {tab === "methods" ? <MethodsTab course={course.id} instances={instances} roles={roles} groups={systemGroups} /> : null}
      {tab === "requests" ? <RequestsTab requests={requests} instances={instances} /> : null}
      {tab === "groups" ? <GroupsTab course={course.id} groups={groups} sets={sets} people={people} /> : null}
    </Stack>
  );
}
