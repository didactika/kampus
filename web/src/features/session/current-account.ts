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


/** The account of the person whose request is rendered, asked of the API once per request. */

import { redirect } from "next/navigation";

import { ApiError, isAbsent } from "../../api/problem";
import { optional, serverApi } from "../../api/server";
import type { Me, Profile } from "../../api/types";
import { nameOf } from "../account/names";

/** The signed-in account, or none. */
export const currentAccount = () => optional<Me | null>("/identity/me", null);

/** The name of the signed-in person as the client writes it: that of their profile before their username; empty for nobody. */
export async function currentName(): Promise<string> {
  const [account, profile] = await Promise.all([currentAccount(), optional<Profile | null>("/users/me/profile", null)]);
  return account ? nameOf(profile, account) : "";
}

/**
 * The signed-in account of a page that needs one: whoever is not signed in is sent to sign in, and told why when the
 * campus began to ask them for a second factor. A page renders beside its
 * layout, which also sends them, so it cannot count on the layout having done it first.
 */
export async function signedInAccount(): Promise<Me> {
  let factor = false;
  try {
    return await serverApi<Me>("/identity/me");
  } catch (failure) {
    if (!isAbsent(failure)) throw failure;
    factor = failure instanceof ApiError && failure.code === "identity.second_factor_demanded";
  }
  redirect(factor ? "/sign-in?changed=factor" : "/sign-in");
}
