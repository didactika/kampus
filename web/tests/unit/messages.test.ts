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

/** How conversations are named and how a message written as plain text is sent. */

import { describe, expect, it } from "vitest";

import { initialsOf, nameOf, richOf, titleOf, type Conversation } from "../../src/features/messages/types";
import { translator } from "../../src/i18n/translator";

const t = translator("en");
const names = new Map([
  ["lea", "Lea Martín"],
  ["max", "Max"],
  ["ghost", ""],
]);

/** A conversation of some people. */
function conversation(kind: string, members: string[], title: string | null = null): Conversation {
  return { id: "c", kind, title, course_group: null, members, last_message_at: null, unread: 0, muted: false };
}

describe("the name of a conversation", () => {
  it("is its title, or the people in it besides the reader", () => {
    expect(titleOf(conversation("group", ["me", "lea", "max"], "Study group"), "me", names, t)).toBe("Study group");
    expect(titleOf(conversation("direct", ["me", "lea"]), "me", names, t)).toBe("Lea Martín");
    expect(titleOf(conversation("group", ["me", "lea", "max"]), "me", names, t)).toBe("Lea Martín, Max");
  });

  it("tells someone with no name, and a conversation everyone else left", () => {
    expect(nameOf("ghost", names, t)).toBe(t("messages.unnamed"));
    expect(nameOf("nobody", names, t)).toBe(t("messages.unnamed"));
    expect(titleOf(conversation("group", ["me"]), "me", names, t)).toBe(t("messages.alone"));
  });

  it("stands for a name with its first and last letters", () => {
    expect(initialsOf("Lea Martín")).toBe("LM");
    expect(initialsOf("max")).toBe("M");
    expect(initialsOf("  ")).toBe("?");
  });
});

describe("a message written as plain text", () => {
  it("is sent as paragraphs, its marks told as text", () => {
    expect(richOf("Hello\nthere\n\nSee <b>you</b> & bye ")).toBe("<p>Hello<br>there</p><p>See &lt;b&gt;you&lt;/b&gt; &amp; bye</p>");
  });
});
