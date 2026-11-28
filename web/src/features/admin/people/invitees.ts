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


/** The emails of a list of people to invite, written by hand or read from a file such as a spreadsheet saved as CSV. */

/** The most people invited at once. */
export const MOST_INVITED = 500;

/** A loose check of an email: something, an at sign, a domain with a dot. */
const EMAIL = /^[^\s@,;"'<>]+@[^\s@,;"'<>]+\.[^\s@,;"'<>]+$/;

/** The people of a list: the emails it holds, once each and in their order, and the pieces that are not emails. */
export interface Invitees {
  readonly emails: readonly string[];
  readonly invalid: readonly string[];
}

/**
 * `inviteesOf("ada@example.org, grace@example.org")`: the emails of a text, split by lines, commas, semicolons or
 * tabs; quotes around a value are dropped and a header such as "email" is ignored.
 */
export function inviteesOf(text: string): Invitees {
  const seen = new Set<string>();
  const emails: string[] = [];
  const invalid: string[] = [];
  for (const raw of text.split(/[\n\r,;\t]+/)) {
    const piece = raw.trim().replace(/^["']|["']$/g, "").trim();
    if (!piece || /^e-?mail$/i.test(piece)) continue;
    if (!EMAIL.test(piece)) {
      invalid.push(piece);
      continue;
    }
    const email = piece.toLowerCase();
    if (!seen.has(email)) {
      seen.add(email);
      emails.push(email);
    }
  }
  return { emails, invalid };
}
