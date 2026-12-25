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

/** A section of a course for a test alone, where it adds the activities it needs. */

import { type Page, test } from "@playwright/test";

import { change, editMode, firstCourse, remove, stamp } from "./support";

/** A course module as the API gives it. */
export interface Made {
  readonly id: string;
  readonly scope: string;
}

/** A section of its own in the first course, with what a test adds to it, taken away when the test ends. */
export async function furnished(page: Page, undo: (what: () => Promise<unknown>) => void) {
  const course = await firstCourse(page);
  test.skip(!(await editMode(page).isVisible()), "the account does not build this course");
  const name = `E2E ${stamp()}`;
  const section = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/sections`, { title: name });
  undo(() => remove(page, `/courses/sections/${section.id}`));
  const add = async (type: string, title: string, settings: object = {}): Promise<Made> => {
    const made = await change<Made>(page, "POST", `/activities/sections/${section.id}/course-modules`, { type, title, settings });
    undo(async () => {
      await change(page, "DELETE", `/activities/course-modules/${made.id}`);
      await change(page, "DELETE", `/activities/course-modules/${made.id}/bin`);
    });
    return made;
  };
  return { course, name, add, address: (module: Made) => `/courses/${course}/activities/${module.id}` };
}
