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
 * The progress of a course: for whoever follows everyone in it, the report and what completes it; for whoever learns in
 * it, their own.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { optional } from "../../../../../api/server";
import type { ActivityState, CourseWithOwners, RoleView, Section } from "../../../../../api/types";
import { roleName } from "../../../../../features/admin/roles/words";
import { MyProgress, type OwnStanding } from "../../../../../features/course/progress/MyProgress";
import { ProgressView } from "../../../../../features/course/progress/ProgressView";
import { type Abilities, type CriteriaView, type ModuleView, type PrerequisitesView, type ProgressPage, PROGRESS_TABS } from "../../../../../features/course/progress/types";
import { iconsOf, type Mark, modulesOf, typesOf } from "../../../../../features/course/course-data";
import { openCourse } from "../../../../../features/course/frame/open-course";
import { FOLLOWED, progressAddress } from "../../../../../features/course/reports";
import { askedOf } from "../../../../../features/lists/address";
import { TABLE_SIZE } from "../../../../../features/lists/pages";
import { signedInAccount } from "../../../../../features/session/current-account";
import { requestI18n } from "../../../../../i18n/server";

/** The props of the page. */
interface ProgressProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata({ params }: ProgressProps): Promise<Metadata> {
  const { t } = await requestI18n();
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${(await params).id}`, null);
  return { title: `${t("tracking.title")} · ${course?.full_name ?? ""}` };
}

/** A page of the report with nobody. */
const NOBODY: ProgressPage = { rows: [], next: null, total: 0 };

/** What the own progress of the person shows: where they stand in the course, and the activities that count, by section. */
async function ownProgress(id: string, sections: readonly Section[]) {
  const [standing, states, rules, marks, lists, icons] = await Promise.all([
    optional<OwnStanding | null>(`/progress/courses/${id}/my-course-progress`, null),
    optional<ActivityState[]>(`/progress/courses/${id}/my-progress`, []),
    optional<{ readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []),
    optional<Mark[]>(`/progress/courses/${id}/my-marks`, []),
    modulesOf(id, sections),
    typesOf().then(iconsOf),
  ]);
  const counted = new Set(rules.map((rule) => rule.course_module));
  return { standing, states, marks, icons, sections: sections.map((section, at) => ({ id: section.id, title: section.title, modules: (lists[at] ?? []).filter((module) => counted.has(module.id)) })) };
}

/** The progress of a course. */
export default async function ProgressPage({ params, searchParams }: ProgressProps) {
  const { id } = await params;
  const asked = await searchParams;
  const [{ campus }, { t }, open, abilities, sections] = await Promise.all([
    signedInAccount(),
    requestI18n(),
    openCourse(id),
    optional<Abilities | null>(`/progress/courses/${id}/abilities`, null),
    optional<Section[]>(`/courses/courses/${id}/sections`, []),
  ]);
  if (!open || !abilities) notFound();
  const { course, can } = open;
  // The report is for whoever follows everyone; what completes the course, also for whoever sets it.
  if (!(abilities.view_all || abilities.manage)) {
    if (!can.has("progress.view_own")) notFound();
    return <MyProgress course={id} {...await ownProgress(id, sections)} />;
  }
  const tab = abilities.view_all ? (PROGRESS_TABS.find((value) => value === asked["tab"]) ?? "report") : "criteria";
  const lists = await modulesOf(id, sections);
  const address = progressAddress(id, askedOf(FOLLOWED, asked))(TABLE_SIZE);
  /** How many people take part, or completed the course: what the report counts, without its people. */
  const count = async (state: string) => (await optional<ProgressPage>(progressAddress(id, { ...FOLLOWED, state })(1), NOBODY)).total;
  const modules: ModuleView[] = sections.flatMap((section, i) => (lists[i] ?? []).map((m) => ({ id: m.id, title: m.title, section: section.title ?? t("builder.section.untitled") })));
  const [report, rules, criteria, prerequisites, tree, roles] = await Promise.all([
    tab === "report" ? Promise.all([optional<ProgressPage>(address, NOBODY), count("all"), count("completed")]).then(([page, total, completed]) => ({ people: { address, page }, standing: { total, completed } })) : Promise.resolve(null),
    // The course modules that require something of a person are those that count towards progress.
    tab === "report" ? optional<{ readonly course_module: string }[]>(`/progress/courses/${id}/rules`, []) : Promise.resolve(modules.map((m) => ({ course_module: m.id }))),
    optional<CriteriaView>(`/progress/courses/${id}/criteria`, { aggregation: "all", final: false, criteria: [] }),
    tab === "criteria" ? optional<PrerequisitesView>(`/progress/courses/${id}/prerequisites`, { requires: [], required_by: [] }) : Promise.resolve({ requires: [], required_by: [] } as PrerequisitesView),
    optional<{ readonly records: readonly { readonly id: string; readonly title: string; readonly kind: string }[] }>(`/records/courses/${id}/records`, { records: [] }),
    // Through the scope of the course, where a teacher of the course is allowed to read them.
    optional<RoleView[]>(`/access/scopes/${course.scope}/roles`, []),
  ]);
  // The courses named by what completes this one, or required with it; any other is found when it is looked for.
  const mentioned = new Set([...criteria.criteria.flatMap((c) => (c.kind === "course" ? [c.course] : [])), ...prerequisites.requires, ...prerequisites.required_by]);
  const courses = (await Promise.all([...mentioned].map((other) => optional<CourseWithOwners | null>(`/courses/courses/${other}`, null)))).filter((other) => other !== null).map((other) => ({ value: other.id, label: other.full_name }));
  const records = tree.records.map((r) => ({ id: r.id, title: r.kind === "course_total" ? t("grades.course.total") : r.title }));
  const courseRoles = roles.filter((r) => r.kinds.includes("course")).map((r) => ({ id: r.id, name: roleName(t, r) }));
  const counted = new Set(rules.map((r) => r.course_module));
  return (
    <ProgressView
      campus={campus}
      course={{ id, full_name: course.full_name }}
      tab={tab}
      report={report}
      modules={modules.filter((m) => counted.has(m.id))}
      names={{
        modules: Object.fromEntries(modules.map((m) => [m.id, m.title])),
        records: Object.fromEntries(records.map((r) => [r.id, r.title])),
        roles: Object.fromEntries(courseRoles.map((r) => [r.id, r.name])),
        courses: Object.fromEntries(courses.map((c) => [c.value, c.label])),
      }}
      criteria={criteria}
      prerequisites={prerequisites}
      records={records}
      roles={courseRoles}
      courses={courses}
      abilities={abilities}
    />
  );
}
