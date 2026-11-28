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


/** The emails of a list of people to invite, as written by hand or read from a file. */

import { describe, expect, it } from "vitest";

import { inviteesOf } from "../../src/features/admin/people/invitees";

describe("the people of a list to invite", () => {
  it("are its emails split by lines, commas, semicolons or tabs, once each and in lowercase", () => {
    expect(inviteesOf("Ada@Example.org, grace@example.org\nalan@example.org;ada@example.org\tlin@example.org").emails).toEqual([
      "ada@example.org",
      "grace@example.org",
      "alan@example.org",
      "lin@example.org",
    ]);
  });

  it("read a file saved as CSV, with its header and quotes", () => {
    const list = inviteesOf('"email"\r\n"ada@example.org"\r\n"grace@example.org"\r\n');
    expect(list.emails).toEqual(["ada@example.org", "grace@example.org"]);
    expect(list.invalid).toEqual([]);
  });

  it("leave out what is not an email, and say so", () => {
    const list = inviteesOf("ada@example.org, Ada Lovelace, grace@");
    expect(list.emails).toEqual(["ada@example.org"]);
    expect(list.invalid).toEqual(["Ada Lovelace", "grace@"]);
  });
});
