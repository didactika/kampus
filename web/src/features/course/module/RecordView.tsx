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

/**
 * Tells the server that the person has opened an activity, which completes the ones that ask to be seen. It is told
 * from the browser, so a page read ahead of time by a link never counts as seen.
 */

import { useRouter } from "next/navigation";
import { useEffect } from "react";

import { browserApi } from "../../../api/browser";
import type { ActivityState } from "../../../api/types";

/** `<RecordView module={id} state="not_started" />` */
export function RecordView({ module, state }: { readonly module: string; readonly state: string | undefined }) {
  const router = useRouter();
  useEffect(() => {
    let current = true;
    // Whoever looks without taking part, such as a guest, has no progress to keep: the page reads the same.
    browserApi<ActivityState>(`/progress/course-modules/${module}/views`, { method: "POST" })
      .then((now) => {
        if (current && state !== undefined && now.state !== state) router.refresh();
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
    // Once per activity opened: the state it had is only compared with the first answer.
  }, [module]);
  return null;
}
