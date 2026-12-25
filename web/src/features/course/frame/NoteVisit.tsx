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

/** Notes that the person opened a course: once for each time they come to it, whatever pages of it they read, and in the browser, so a page the client reads ahead is no visit. Seen as another role, nobody visits it. */

import { useEffect } from "react";

import { browserApi } from "../../../api/browser";
import { useViewing } from "../../view-as/Viewing";

/** `<NoteVisit course={id} />` */
export function NoteVisit({ course }: { readonly course: string }) {
  const viewing = Boolean(useViewing());
  useEffect(() => {
    // The page is read whether or not its visit could be noted.
    if (!viewing) browserApi(`/activities/courses/${course}/visits`, { method: "POST" }).catch(() => undefined);
  }, [course, viewing]);
  return null;
}
