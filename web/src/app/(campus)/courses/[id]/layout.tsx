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

/** What is around every page of a course: they speak the language the course is given in, with the words of the course. */

import type { ReactNode } from "react";

import { SpokenIn } from "../../../../features/course/SpokenIn";
import { I18nProvider } from "../../../../i18n/I18nProvider";
import { requestI18n } from "../../../../i18n/server";

/** A page of a course in its language. */
export default async function CourseLayout({ children }: { readonly children: ReactNode }) {
  const { language, languages, direction, timeZone, words } = await requestI18n();
  return (
    <I18nProvider language={language} languages={languages} timeZone={timeZone} words={words}>
      <SpokenIn language={language} direction={direction}>
        {children}
      </SpokenIn>
    </I18nProvider>
  );
}
