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
 * The messages of a conversation as they are read: pages of the newest ones and of the earlier ones put together, in
 * the order they were sent.
 */

import type { Message, Page } from "./types";

/** The messages read of a conversation, by id, and where the earlier ones go on; no cursor when none are left. */
export interface ThreadState {
  readonly messages: ReadonlyMap<string, Message>;
  readonly earlier: string | null;
}

/**
 * `withNewest(state, page)`: the messages with the newest page read again. When none of them was known there may be
 * others in between that were not read, so the thread starts again from the page and the ones before it are asked for.
 */
export function withNewest(state: ThreadState | null, page: Page<Message>): ThreadState {
  const apart = !state || (state.messages.size > 0 && page.items.length > 0 && !page.items.some((message) => state.messages.has(message.id)));
  if (apart) return { messages: new Map(page.items.map((message) => [message.id, message])), earlier: page.next };
  return { ...state, messages: new Map([...state.messages, ...page.items.map((message) => [message.id, message] as const)]) };
}

/** The messages with an earlier page. */
export function withEarlier(state: ThreadState, page: Page<Message>): ThreadState {
  return { messages: new Map([...page.items.map((message) => [message.id, message] as const), ...state.messages]), earlier: page.next };
}

/** The messages in the order they were sent, those sent at once by their id. */
export function inOrder(messages: Iterable<Message>): Message[] {
  return [...messages].sort((a, b) => a.sent_at.localeCompare(b.sent_at) || a.id.localeCompare(b.id));
}

/** Whether a conversation holds a message sent after the last one read. */
export function hasNewer(state: ThreadState | null, lastAt: string | null | undefined): boolean {
  if (!state) return true;
  if (!lastAt) return false;
  const newest = Math.max(0, ...[...state.messages.values()].map((message) => new Date(message.sent_at).getTime()));
  return new Date(lastAt).getTime() > newest;
}
