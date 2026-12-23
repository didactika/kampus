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

/** The ways of proving the second factor of a sign-in that this client offers. */

/** A way of proving it. */
export type Method = "totp" | "email" | "recovery_code";

/** What a sign-in that waits for its second factor asks: to prove one of the account, or to set up its first. */
export type Needed = { readonly kind: "prove"; readonly methods: readonly [Method, ...Method[]] } | { readonly kind: "set_up" };

/**
 * `neededBy(["totp"])`: what is asked of an account with these kinds of factor. A recovery code always works in place
 * of a factor, also of one this client does not know; an account with none sets up its first.
 */
export function neededBy(kinds: readonly string[]): Needed {
  if (!kinds.some(Boolean)) return { kind: "set_up" };
  const offered = kinds.filter((kind): kind is "totp" | "email" => kind === "totp" || kind === "email");
  const [first, ...rest] = offered;
  return { kind: "prove", methods: first ? [first, ...rest, "recovery_code"] : ["recovery_code"] };
}
