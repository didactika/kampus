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


/** What the editor of a course asks the API: its sections and course modules added, changed, moved, copied, deleted and restored. */

import { browserApi, versioned } from "../../../api/browser";
import type { CourseModule, Section } from "../../../api/types";

/** Where something goes among its siblings. */
export type Place = { readonly at: "first" | "last" } | { readonly at: "before" | "after"; readonly sibling: string };

/** A section added in a course, under another or at its top. */
export const addSection = (course: string, title: string, parent: string | null) =>
  browserApi<Section>(`/courses/courses/${course}/sections`, { method: "POST", body: { title, parent, place: { at: "last" } } });

/** A section with its title, summary and visibility changed. */
export const saveSection = (section: Section, change: { readonly title?: string | null; readonly summary?: string | null; readonly shown?: boolean }) =>
  browserApi<Section>(`/courses/sections/${section.id}`, {
    method: "PUT",
    headers: versioned(section.version),
    body: {
      title: change.title === undefined ? section.title : change.title,
      summary: change.summary === undefined ? section.summary : change.summary,
      visibility: change.shown === undefined ? section.visibility : change.shown ? { mode: "shown" } : { mode: "hidden" },
    },
  });

/** A section moved under a parent, at a place among its siblings. */
export const moveSection = (section: Section, parent: string | null, place: Place) =>
  browserApi(`/courses/sections/${section.id}/move`, { method: "POST", headers: versioned(section.version), body: { parent, place } });

/** A section deleted with what is in it, recoverably. */
export const deleteSection = (section: Section) => browserApi(`/courses/sections/${section.id}`, { method: "DELETE", headers: versioned(section.version) });

/** A deleted section restored with what was deleted with it. */
export const restoreSection = (id: string) => browserApi(`/courses/sections/${id}/restore`, { method: "POST" });

/** A course module of a type added last in a section. */
export const addModule = (section: string, type: string, title: string) =>
  browserApi<CourseModule>(`/activities/sections/${section}/course-modules`, { method: "POST", body: { type, title, place: { at: "last" } } });

/** A course module with its title, visibility, listing and settings changed. */
export const saveModule = (module: CourseModule, change: { readonly title: string; readonly shown: boolean; readonly listed: boolean; readonly settings: Readonly<Record<string, unknown>> }) =>
  browserApi<CourseModule>(`/activities/course-modules/${module.id}`, {
    method: "PUT",
    headers: versioned(module.version),
    body: { title: change.title, on_course_page: change.listed, visibility: change.shown ? { mode: "shown" } : { mode: "hidden" }, settings: change.settings },
  });

/** A course module with only its title or whether it is shown changed. */
export const changeModule = (module: CourseModule, change: { readonly title?: string; readonly shown?: boolean }) =>
  saveModule(module, { title: change.title ?? module.title, shown: change.shown ?? module.visibility.mode !== "hidden", listed: module.on_course_page, settings: module.settings as Readonly<Record<string, unknown>> });

/** A course module moved to a section, at a place among its course modules. */
export const moveModule = (module: CourseModule, section: string, place: Place) =>
  browserApi(`/activities/course-modules/${module.id}/move`, { method: "POST", headers: versioned(module.version), body: { section, place } });

/** A copy of a course module, last in a section. */
export const copyModule = (module: CourseModule, section: string) =>
  browserApi<CourseModule>(`/activities/course-modules/${module.id}/copy`, { method: "POST", body: { section, place: { at: "last" } } });

/** What people did in a course module taken away, so it starts again. */
export const resetModule = (module: CourseModule) => browserApi(`/activities/course-modules/${module.id}/reset`, { method: "POST" });

/** A course module put in the recycle bin of its course. */
export const deleteModule = (module: CourseModule) => browserApi(`/activities/course-modules/${module.id}`, { method: "DELETE" });

/** A course module in the recycle bin removed for good. */
export const emptyFromBin = (id: string) => browserApi(`/activities/course-modules/${id}/bin`, { method: "DELETE" });

/** A course module taken back from the recycle bin. */
export const restoreModule = (id: string) => browserApi(`/activities/course-modules/${id}/restore`, { method: "POST" });
