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
// @package   kampus-activity-forum
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * What the pages of a forum share: what they read, where, and what a discussion shows once more of it arrives or something
 * is written in it.
 */

import type { Schema } from "@kampus/sdk";
import type { useI18n, Words } from "@kampus/web/host/client";
import { listAddress, type PageAddress } from "@kampus/web/host/lists";

/** A forum as the person finds it. */
export type Forum = Schema<"ActivityForumForum">;

/** What the person follows of a forum. */
export type Following = Schema<"ActivityForumFollowing">;

/** A discussion, and a page of them. */
export type Discussion = Schema<"ActivityForumDiscussion">;
export type Discussions = Schema<"ActivityForumDiscussions">;

/** A message, one of its files, and a part of the messages of a discussion. */
export type Message = Schema<"ActivityForumMessage">;
export type MessageFile = Schema<"ActivityForumMessageFile">;
export type Messages = Schema<"ActivityForumMessages">;

/** What a message was before each change. */
export type Versions = Schema<"ActivityForumVersions">;

/** A message a search found. */
export type Found = Schema<"ActivityForumFound">;

/** A group of the course. */
export type Named = Schema<"ActivityForumNamed">;

/** Where a forum is: its address in the campus, its course module and the scope of its files. */
export interface Place {
  readonly href: string;
  readonly module: string;
  readonly scope: string;
}

/** What the list shows when nobody asks anything: every discussion. */
export const USUAL = { q: "", show: "all", group: "" } as const;

/** How many answers a part of a discussion brings. */
export const PART = 20;

/** Where the pages of the discussions are read. */
export function discussionsAddress(module: string, { show, group }: Readonly<Pick<Record<keyof typeof USUAL, string>, "show" | "group">>): PageAddress {
  return listAddress(`/activity_forum/forums/${module}/discussions`, { unread: show === "unread" ? "true" : undefined, group });
}

/** Whether some words may be searched: one of them has two letters. */
export const searches = (words: string): boolean => words.split(/\s+/).some((word) => [...word].length > 1);

/** Where a part of a discussion is read: the one after or before another, the one with a message, or what was not read. */
export function partAddress(discussion: string, turn: Readonly<Partial<Record<"after" | "before" | "message" | "unread", string>>>): string {
  return listAddress(`/activity_forum/discussions/${discussion}/messages`, turn)(PART);
}

/** The address of a discussion of a forum, by that of the forum; at a message of it when one is given. */
export function discussionHref(forum: string, discussion: string, message?: string): string {
  return `${forum}?${new URLSearchParams({ discussion, ...(message ? { message } : {}) })}`;
}

/** What shows of a discussion with the part after it. */
export const withLater = (now: Messages, part: Messages): Messages => ({ ...part, items: [...now.items, ...part.items], before: now.before, previous: now.previous });

/** What shows of a discussion with the part before it. */
export const withEarlier = (now: Messages, part: Messages): Messages => ({ ...part, items: [...part.items, ...now.items], next: now.next });

/** What shows of a discussion with a message as it is now, and the title it has with the one that starts it. */
export const withChanged = (now: Messages, message: Message, title: string | null = now.discussion.title ?? null): Messages => ({
  ...now,
  discussion: { ...now.discussion, title },
  first: now.first?.id === message.id ? message : now.first,
  items: now.items.map((one) => (one.id === message.id ? { ...message, unread: one.unread } : one)),
});

/**
 * What shows of a discussion with an answer just written, in its place: at the end or, when it hangs from another, after
 * all that hangs from it. Nothing when that place has not been read yet.
 */
export function withAnswer(now: Messages, message: Message): Messages | null {
  const root = message.under;
  const last = root ? now.items.findLastIndex((one) => one.id === root || one.under === root) : now.items.length - 1;
  if ((root && last < 0) || (last === now.items.length - 1 && now.next)) return null;
  const { discussion } = now;
  return {
    ...now,
    discussion: { ...discussion, answers: (discussion.answers ?? 0) + 1 },
    items: [...now.items.slice(0, last + 1), message, ...now.items.slice(last + 1)],
  };
}

/** What was shown without a gap, from one message to another; from the start of the discussion without the first. */
export interface Shown {
  readonly from: string | null;
  readonly through: string;
}

/** What was shown of a discussion, in the runs that have no gap: each one is noted as read. */
export function shownOf(now: Messages, seen: ReadonlySet<string>): Shown[] {
  const runs: Shown[] = [];
  let from: string | null | undefined;
  now.items.forEach((one, at) => {
    if (!seen.has(one.id)) {
      from = undefined;
      return;
    }
    if (from === undefined) from = at === 0 && !now.previous ? null : one.id;
    else runs.pop();
    runs.push({ from, through: one.id });
  });
  return runs;
}

/** The words for what a forum refuses. */
export function refusals(t: ReturnType<typeof useI18n>["t"]): Words {
  return Object.fromEntries(
    ["answered", "too_late", "limit_reached", "already_started", "closed", "discussion_closed", "not_to_answer", "other_group", "discussion_not_found", "message_not_found", "message_invalid", "file_too_large", "always_told"].map((code) => [
      `activity_forum.${code}`,
      t(`activity_forum.failed.${code}`),
    ]),
  );
}
