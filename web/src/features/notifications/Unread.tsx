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
 * How many notifications the person has not read, known by the bar of the campus and changed by whatever reads one, so
 * the count is right without asking for the page again; new ones are looked for while the page is in sight.
 */

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

import { browserApi } from "../../api/browser";
import type { Inbox } from "../../api/types";
import { usePolling } from "../shell/usePolling";

/** Every how long new notifications are looked for, in milliseconds. */
const EVERY = 60_000;

/** The count and how to change it. */
export interface Unread {
  readonly unread: number;
  /** Sets the count, from a list just read or from the one before. */
  readonly setUnread: (next: number | ((count: number) => number)) => void;
}

const UnreadContext = createContext<Unread>({ unread: 0, setUnread: () => undefined });

/** Holds the count for the pages under it; `initial` is what the server read, or null for whoever has no inbox. */
export function UnreadProvider({ initial, children }: { readonly initial: number | null; readonly children: ReactNode }) {
  const [unread, set] = useState(initial ?? 0);
  useEffect(() => {
    set(initial ?? 0);
  }, [initial]);
  const look = useCallback(async () => set((await browserApi<Inbox>("/notify/inbox?limit=1")).unread), []);
  usePolling(look, initial === null ? null : EVERY);
  const setUnread = useCallback((next: number | ((count: number) => number)) => set((count) => Math.max(0, typeof next === "function" ? next(count) : next)), []);
  const value = useMemo(() => ({ unread, setUnread }), [unread, setUnread]);
  return <UnreadContext.Provider value={value}>{children}</UnreadContext.Provider>;
}

/** `const { unread, setUnread } = useUnread()` */
export function useUnread(): Unread {
  return useContext(UnreadContext);
}
