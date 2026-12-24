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
 * A course: its head, then the widgets its teachers arranged for its page (courses.course), each taking what it shows
 * from what the page read once for the person; the default page when nothing was arranged. In the edit mode, whoever
 * may do so arranges the page and edits the content of the course where it is read.
 */

import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { isAbsent } from "../../../../../api/problem";
import { optional } from "../../../../../api/server";
import type { CourseWithOwners, Layout, Placement, Tree } from "../../../../../api/types";
import { courseData, listed, NO_RECORDS } from "../../../../../features/course/course-data";
import { ContentEditor } from "../../../../../features/course/builder/ContentEditor";
import type { ModuleType } from "../../../../../features/course/builder/types";
import type { Door } from "../../../../../features/course/CourseDoor";
import { CourseDoor } from "../../../../../features/course/LazyCourseDoor";
import { CourseCover } from "../../../../../features/course/CourseCover";
import { STANDARD_GRID } from "../../../../../features/dashboard/default-layout";
import { ArrangedPage } from "../../../../../features/layouts/ArrangedPage";
import { renderWidgets } from "../../../../../features/layouts/render-widgets";
import { shownHere } from "../../../../../features/plugins/names";
import { abilitiesIn } from "../../../../../features/session/abilities";
import { signedInAccount } from "../../../../../features/session/current-account";
import { EditModeOn } from "../../../../../features/shell/EditMode";
import { requestI18n } from "../../../../../i18n/server";
import { OUTLINES } from "../../../../../plugins/outlines.generated";

/** The widget that shows the content of the course, edited where it is. */
const CONTENT_WIDGET = "widget_course_content";

/** The page kind of a course. */
const COURSE_PAGE = "courses.course";

/** The page of a course until its teachers arrange their own: the content, and beside it the progress and the grades. Its summary and its dates are in its cover. */
const DEFAULT_COURSE: readonly Placement[] = [
  { widget: CONTENT_WIDGET, x: 0, y: 0, w: 8, h: 10, settings: { collapsed: false }, pinned: false, locked: false, held: false, grows: true, permission: null },
  { widget: "widget_course_progress", x: 8, y: 0, w: 4, h: 3, settings: { heading: "" }, pinned: false, locked: false, held: false, grows: false, permission: null },
  { widget: "widget_course_grades", x: 8, y: 3, w: 4, h: 4, settings: { heading: "" }, pinned: false, locked: false, held: false, grows: false, permission: null },
  { widget: "widget_upcoming", x: 8, y: 7, w: 4, h: 4, settings: { days: 30 }, pinned: false, locked: false, held: false, grows: false, permission: null },
];

/** The props of a page of a course. */
interface CoursePageProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly searchParams: Promise<{ readonly edit?: string | string[] }>;
}

/** What the editor of the content needs besides the course itself: the types to add, and what a condition may refer to. */
async function editorOf(id: string) {
  const [types, groups, tree] = await Promise.all([
    optional<ModuleType[]>("/activities/types", []),
    optional<{ readonly id: string; readonly name: string }[]>(`/courses/courses/${id}/groups`, []),
    optional<Tree>(`/records/courses/${id}/records`, NO_RECORDS),
  ]);
  return { types, groups: groups.map(({ id: group, name }) => ({ id: group, name })), records: tree.records.map(({ id: record, title }) => ({ id: record, title })) };
}

/** The title of the page: the name of the course. */
export async function generateMetadata({ params }: Pick<CoursePageProps, "params">): Promise<Metadata> {
  const { id } = await params;
  const course = await optional<CourseWithOwners | null>(`/courses/courses/${id}`, null);
  return { title: course?.full_name ?? "" };
}

/** A course as the person sees it. */
export default async function CoursePage({ params, searchParams }: CoursePageProps) {
  const [{ id }, asked] = await Promise.all([params, searchParams]);
  const absent = (failure: unknown) => {
    if (isAbsent(failure)) notFound();
    throw failure;
  };
  const [account, { language, plugins }, data, door] = await Promise.all([
    signedInAccount(),
    requestI18n(),
    courseData(id).catch(absent),
    optional<Door | null>(`/enrol/courses/${id}/door`, null),
  ]);
  if (!data.course.enters) {
    return (
      <>
        <CourseCover course={data.course} category={data.categoryPath} />
        <CourseDoor door={door} />
      </>
    );
  }
  // Whoever is already in finds the ways in only when there is one to take, such as a guest who may enrol.
  const outside = door && !door.enrolled && (data.course.guest || door.request || door.ways.length > 0) ? door : null;
  const [layout, can] = await Promise.all([optional<Layout | null>(`/customise/scopes/${data.course.scope}/layouts/${COURSE_PAGE}`, null), abilitiesIn(data.course.scope)]);
  const placements = layout?.placements.length ? layout.placements : DEFAULT_COURSE;
  // The content is presented by the outline the course chooses, or the standard one when it is not installed.
  const outline = OUTLINES[data.course.outline] ?? OUTLINES["outline_sections"];
  const page = { ...data, modules: listed(data.modules) };
  const context = {
    campus: account.campus,
    page: { kind: COURSE_PAGE, scope: data.course.scope },
    course: data,
    outline: ({ collapsed }: { readonly collapsed: boolean }) => (outline ? outline.render({ course: page, collapsed, language }) : null),
  };
  const grid = layout ? { columns: layout.grid.columns, row: layout.grid.row_pixels } : STANDARD_GRID;
  const [widgets, editor] = await Promise.all([renderWidgets(placements, context, language, grid.row), can.has("activities.module.manage") ? editorOf(id) : null]);
  return (
    <>
      <CourseCover course={data.course} category={data.categoryPath} activities={page.modules.flat().filter((one) => data.inline[one.id] === undefined).length} />
      {asked.edit !== undefined ? <EditModeOn /> : null}
      {outside ? <CourseDoor door={outside} reading={data.course.guest} /> : null}
      <ArrangedPage
        scope={data.course.scope}
        pageKind={COURSE_PAGE}
        grid={grid}
        widgets={widgets}
        editable={layout?.editable ?? false}
        lockable={layout?.lockable ?? false}
        editors={editor ? { [CONTENT_WIDGET]: <ContentEditor course={id} sections={data.sections} modules={data.modules} {...editor} arranges={can.has("courses.section.manage")} governs={can.has("access.review") && can.has("access.override.update")} /> } : undefined}
        available={shownHere(layout?.widgets ?? [], plugins)}
      />
    </>
  );
}
