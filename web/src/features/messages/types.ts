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

/** What the messages of the client read and tell: conversations, their messages and the people in them. */

import type { Schema } from "@kampus/sdk";

import { browserApi } from "../../api/browser";
import type { Translate } from "../../i18n/translator";

/** A conversation, as the person who takes part in it sees it. */
export type Conversation = Schema<"Conversation">;
/** One message of a conversation. */
export type Message = Schema<"Message">;
/** A person of messaging, by the name they go by. */
export type Person = Schema<"Person">;

/** A page of a list. */
export interface Page<T> {
  readonly items: readonly T[];
  readonly next: string | null;
}

/** The names of people, by account. */
export type Names = ReadonlyMap<string, string>;

/** How many accounts one request names. */
const NAMED_AT_ONCE = 50;

/** The names of some accounts the person shares a conversation with; those they share nothing with stay unnamed. */
export async function namesOf(accounts: readonly string[]): Promise<Map<string, string>> {
  const names = new Map<string, string>();
  const wanted = [...new Set(accounts)];
  for (let from = 0; from < wanted.length; from += NAMED_AT_ONCE) {
    const people = await browserApi<Person[]>(`/notify/people?accounts=${wanted.slice(from, from + NAMED_AT_ONCE).join(",")}`);
    for (const person of people) names.set(person.account, person.name);
  }
  return names;
}

/** The name a person is told by: theirs, or what stands for someone with none. */
export function nameOf(account: string, names: Names, t: Translate): string {
  return names.get(account) || t("messages.unnamed");
}

/** What a conversation is called: its title, or the people in it besides the reader. */
export function titleOf(conversation: Conversation, me: string, names: Names, t: Translate): string {
  if (conversation.title) return conversation.title;
  const others = conversation.members.filter((member) => member !== me);
  if (others.length === 0) return t("messages.alone");
  return others.map((member) => nameOf(member, names, t)).join(", ");
}

/** The letters that stand for a name in a circle. */
export function initialsOf(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  return ((words[0]?.[0] ?? "") + (words.length > 1 ? (words.at(-1)?.[0] ?? "") : "")).toUpperCase() || "?";
}

/** Plain text as the rich text a message is sent in: its marks told as text, a paragraph per blank line. */
export function richOf(text: string): string {
  const escaped = text.trim().replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  return escaped
    .split(/\n{2,}/)
    .map((paragraph) => `<p>${paragraph.replace(/\n/g, "<br>")}</p>`)
    .join("");
}
