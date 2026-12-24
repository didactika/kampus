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

/** Notes that the person opened an activity, which may be what completes it: once per visit, and in the browser, so a page the client reads ahead is no visit. Seen as another role, nobody visits it. */

import { useRouter } from "next/navigation";
import { useEffect } from "react";

import { browserApi } from "../../../api/browser";
import type { ActivityState } from "../../../api/types";
import { useViewing } from "../../view-as/Viewing";

/** `<NoteView module={id} state="not_started" />`; the page is read again when opening it changed the state. */
export function NoteView({ module, state }: { readonly module: string; readonly state: string | null }) {
  const router = useRouter();
  const viewing = useViewing();
  useEffect(() => {
    if (viewing) return undefined;
    let current = true;
    browserApi<ActivityState | null>(`/progress/course-modules/${module}/views`, { method: "POST" })
      .then((noted) => {
        if (current && noted && noted.state !== (state ?? "not_started")) router.refresh();
      })
      // Whoever has no progress to keep, such as a guest or a teacher, still reads the activity.
      .catch(() => undefined);
    return () => {
      current = false;
    };
    // The state is what the page had when it opened: the refresh that follows is not another visit.
  }, [module]);
  return null;
}
