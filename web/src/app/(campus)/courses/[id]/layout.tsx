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
 * What is around every page of a course: they speak the language the course is given in, with its words, under the head
 * and the tabs of the course. A course that does not exist, or that the person does not see, is not found.
 */

import { cookies } from "next/headers";
import { notFound } from "next/navigation";
import type { ReactNode } from "react";

import { CourseFrame } from "../../../../features/course/frame/CourseFrame";
import { INDEX_COOKIE } from "../../../../features/course/frame/index-cookie";
import { IndexProvider } from "../../../../features/course/frame/IndexState";
import { NoteVisit } from "../../../../features/course/frame/NoteVisit";
import { openCourse } from "../../../../features/course/frame/open-course";
import { coursePlaces } from "../../../../features/course/frame/tabs";
import { SpokenIn } from "../../../../features/course/SpokenIn";
import { I18nProvider } from "../../../../i18n/I18nProvider";
import { requestI18n } from "../../../../i18n/server";

/** The props of the frame of the pages of a course. */
interface CourseLayoutProps {
  readonly params: Promise<{ readonly id: string }>;
  readonly children: ReactNode;
}

/** A page of a course in its frame and its language. */
export default async function CourseLayout({ params, children }: CourseLayoutProps) {
  const [open, { language, languages, direction, timeZone, words, plugins }, jar] = await Promise.all([openCourse((await params).id), requestI18n(), cookies()]);
  if (!open) notFound();
  return (
    <I18nProvider language={language} languages={languages} timeZone={timeZone} words={words} more={plugins.texts}>
      <SpokenIn language={language} direction={direction}>
        {open.course.enters ? <NoteVisit course={open.course.id} /> : null}
        <IndexProvider open={jar.get(INDEX_COOKIE)?.value !== "closed"}>
          <CourseFrame course={open.course} trail={open.trail} places={coursePlaces(open.can)} viewsAs={open.can.has("access.view_as")}>
            {children}
          </CourseFrame>
        </IndexProvider>
      </SpokenIn>
    </I18nProvider>
  );
}
