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
 * What waits for the person, known by the bar of the campus: how many notifications they have not read and how many
 * conversations hold a message they have not. Whatever reads one changes the count, so it is right without asking for
 * the page again; new ones are looked for while the page is in sight.
 */

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

import { browserApi } from "../../api/browser";
import type { Inbox } from "../../api/types";
import { usePolling } from "../shell/usePolling";

/** Every how long new ones are looked for, in milliseconds. */
const EVERY = 60_000;

/** What waits, as the inbox tells it. */
export type Waiting = Pick<Inbox, "unread" | "unread_conversations">;

/** The counts and how to change them. */
export interface Unread {
  /** How many notifications are not read. */
  readonly unread: number;
  /** How many conversations hold a message not read. */
  readonly conversations: number;
  /** Sets the count of the notifications, from a list just read or from the one before. */
  readonly setUnread: (next: number | ((count: number) => number)) => void;
  /** Reads both counts again, such as after reading a conversation. */
  readonly look: () => void;
}

const NONE: Waiting = { unread: 0, unread_conversations: 0 };

const UnreadContext = createContext<Unread>({ unread: 0, conversations: 0, setUnread: () => undefined, look: () => undefined });

/** Holds the counts for the pages under it; `initial` is what the server read, or null for whoever has no inbox. */
export function UnreadProvider({ initial, children }: { readonly initial: Waiting | null; readonly children: ReactNode }) {
  const [waiting, set] = useState(initial ?? NONE);
  const has = initial !== null;
  const { unread: notifications, unread_conversations: conversations } = initial ?? NONE;
  useEffect(() => {
    set({ unread: notifications, unread_conversations: conversations });
  }, [notifications, conversations]);
  const read = useCallback(async () => set(await browserApi<Inbox>("/notify/inbox?limit=1")), []);
  usePolling(read, has ? EVERY : null);
  const setUnread = useCallback((next: number | ((count: number) => number)) => set((now) => ({ ...now, unread: Math.max(0, typeof next === "function" ? next(now.unread) : next) })), []);
  const look = useCallback(() => {
    if (has) read().catch(() => undefined);
  }, [has, read]);
  const value = useMemo(() => ({ unread: waiting.unread, conversations: waiting.unread_conversations, setUnread, look }), [waiting, setUnread, look]);
  return <UnreadContext.Provider value={value}>{children}</UnreadContext.Provider>;
}

/** `const { unread, setUnread } = useUnread()` */
export function useUnread(): Unread {
  return useContext(UnreadContext);
}
