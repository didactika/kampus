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
 * The host API of the web client for plugins, on the server: what a plugin may use of the client, and nothing else.
 * A plugin imports the design system (`@kampus/ui`), the types of the API (`@kampus/sdk`) and this; in the browser,
 * `@kampus/web/host/client`. Whatever is not exported here is the inside of the client and may change at any time.
 */

export type { OutlinePlugin, OutlineProps, PageContext, Widget, WidgetPlugin, WidgetProps, WidgetSize } from "./widget";
export type { ActivityPage, ActivityPageProps, ActivityPlugin, ActivityProps } from "./activity";
export { activityHref } from "./activity";
export { fitting, heightOf, number, text } from "./widget";
export { translated } from "../features/editor/translated";
export { Content } from "../features/editor/Content";
export { EditableRichText, EditableText } from "../features/editor/EditInPlace";

export { optional, serverApi } from "../api/server";
export { ApiError } from "../api/problem";
export type { Inbox } from "../api/types";
export { requestI18n } from "../i18n/server";
export { requestTerms } from "../features/terms/server";
export type { TermForms, Terms } from "../features/terms/terms";
export { currentAccount, currentName } from "../features/session/current-account";

export { catalogueCount, searchCatalogue, type CatalogueCount } from "../features/courses/catalogue";
export { coursesInProgress, myCourses, myCoursesCounts } from "../features/courses/own-courses";
export type { OwnCourses } from "../features/courses/my-courses";
export { listSizes } from "../features/lists/list-sizes";
export { CourseCatalogue } from "../features/courses/LazyCourseCatalogue";
export { CourseOutline } from "../features/course/CourseOutline";
export { CalendarCard, GradesCard, ProgressCard, SummaryCard } from "../features/course/CourseCards";
export { gradeText, type Showing } from "../features/course/grades/show";
export { datesAhead, type DatesAhead } from "../features/calendar/dates-ahead";
export { DAYS_AHEAD, iconsOf, typesOf } from "../features/course/course-data";
export { EmptyState } from "../features/shell/EmptyState";
export { isDone } from "../features/course/activity-look";
export { advanceOf, type Advance } from "../features/course/advance";
