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

/** The progress of a course in tabs: the report of its people, and what completes it. */

import Stack from "@mui/material/Stack";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import Link from "next/link";

import { Icon, type SelectOption } from "@kampus/ui";

import { useI18n } from "../../../i18n/I18nProvider";
import { PageHeader } from "../../shell/PageHeader";
import { CriteriaEditor } from "./CriteriaEditor";
import { ProgressReport } from "./ProgressReport";
import { type Abilities, type CriteriaView, type ModuleView, type Names, type PrerequisitesView, type ProgressRow, PROGRESS_TABS, type ProgressTab } from "./types";

/** The icon of each tab. */
const ICONS: Readonly<Record<ProgressTab, string>> = { report: "trending_up", criteria: "task_alt" };

/** The props of `ProgressView`. */
export interface ProgressViewProps {
  readonly campus: string;
  readonly course: { readonly id: string; readonly full_name: string };
  readonly tab: ProgressTab;
  readonly rows: readonly ProgressRow[];
  /** The course modules that count towards progress, for the report; every one, for the criteria. */
  readonly modules: readonly ModuleView[];
  readonly people: Readonly<Record<string, string>>;
  readonly names: Names;
  readonly criteria: CriteriaView;
  readonly prerequisites: PrerequisitesView;
  readonly records: readonly { readonly id: string; readonly title: string }[];
  readonly roles: readonly { readonly id: string; readonly name: string }[];
  /** The other courses what completes this one names. */
  readonly courses: readonly SelectOption[];
  /** What the reader may do with progress in the course. */
  readonly abilities: Abilities;
  /** Whether more people are followed than the report could read at once. */
  readonly truncated: boolean;
}

/** `<ProgressView course={course} tab="report" … />` */
export function ProgressView({ campus, course, tab, rows, modules, people, names, criteria, prerequisites, records, roles, courses, abilities, truncated }: ProgressViewProps) {
  const { t } = useI18n();
  const base = `/courses/${course.id}/progress`;
  return (
    <Stack spacing={2.5}>
      <PageHeader title={t("tracking.title")} lead={course.full_name} back={{ href: `/courses/${course.id}`, label: t("builder.back") }} />
      <Tabs value={tab} variant="scrollable" allowScrollButtonsMobile aria-label={t("tracking.title")}>
        {PROGRESS_TABS.filter((value) => value !== "report" || abilities.view_all).map((value) => (
          <Tab key={value} value={value} component={Link} href={value === "report" ? base : `${base}?tab=${value}`} label={t(`tracking.tab.${value}`)} icon={<Icon name={ICONS[value]} size="small" />} iconPosition="start" />
        ))}
      </Tabs>
      {tab === "report" ? <ProgressReport rows={rows} modules={modules} people={people} names={names} decides={abilities.decide} approves={abilities.approves} truncated={truncated} /> : null}
      {tab === "criteria" ? <CriteriaEditor campus={campus} course={course.id} criteria={criteria} prerequisites={prerequisites} modules={modules} records={records} roles={roles} courses={courses} names={names} editable={abilities.manage} /> : null}
    </Stack>
  );
}
