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

/** The people who hold a role in a scope, a page at a time, for the server that draws the page and the browser that reads on. */

import type { RoleMember } from "../../../api/types";

/** A page of the people who hold a role. */
export interface MembersPage {
  readonly items: readonly RoleMember[];
  readonly next: string | null;
}

/** Nobody holds it, or the reader may not know who does. */
export const NO_MEMBERS: MembersPage = { items: [], next: null };

/** `membersAddress(campus, role, page.next)`: where a page of those who hold a role in a scope is read. */
export function membersAddress(scope: string, role: string, after?: string | null): string {
  const address = `/users/scopes/${scope}/roles/${role}/members`;
  return after ? `${address}?after=${encodeURIComponent(after)}` : address;
}

/** `memberName(member)`: the name they show, else the one they sign in with, else their account. */
export function memberName(member: Pick<RoleMember, "name" | "username" | "account">): string {
  return member.name || member.username || member.account;
}
