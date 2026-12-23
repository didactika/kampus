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

/** The messages of a conversation as its pages are read. */

import { describe, expect, it } from "vitest";

import { hasNewer, inOrder, withEarlier, withNewest } from "../../src/features/messages/thread-state";
import type { Message, Page } from "../../src/features/messages/types";

/** A message sent some minutes past ten. */
const message = (minute: number): Message => ({ id: `m${minute}`, sent_at: `2030-01-15T10:${String(minute).padStart(2, "0")}:00Z` }) as Message;

/** A page of messages. */
const page = (minutes: number[], next: string | null = null): Page<Message> => ({ items: minutes.map(message), next }) as Page<Message>;

/** The minutes of the messages of a thread, in order. */
const minutes = (messages: Iterable<Message>) => inOrder(messages).map((one) => Number(one.id.slice(1)));

describe("a conversation read by pages", () => {
  it("puts the newest and the earlier ones together", () => {
    const first = withNewest(null, page([8, 9, 10], "before-8"));
    const more = withEarlier(first, page([5, 6, 7], null));
    const newer = withNewest(more, page([9, 10, 11], "before-9"));
    expect(minutes(newer.messages.values())).toEqual([5, 6, 7, 8, 9, 10, 11]);
    expect(newer.earlier).toBeNull();
  });

  it("starts again when it missed messages in between, so no gap is hidden", () => {
    const known = withNewest(null, page([1, 2], "before-1"));
    const back = withNewest(known, page([40, 41], "before-40"));
    expect(minutes(back.messages.values())).toEqual([40, 41]);
    expect(back.earlier).toBe("before-40");
  });

  it("is read again only when the conversation has something newer", () => {
    const state = withNewest(null, page([1, 2]));
    expect(hasNewer(null, null)).toBe(true);
    expect(hasNewer(state, message(2).sent_at)).toBe(false);
    expect(hasNewer(state, message(3).sent_at)).toBe(true);
    expect(hasNewer(state, null)).toBe(false);
  });
});
