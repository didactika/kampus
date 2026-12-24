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
 * Runs before every page: tells its address to what is rendered, which speaks the language of the course it is of, and
 * gives the request a nonce and its content security policy, which Next.js applies to its own scripts and the layout to
 * the scripts and styles of the design system.
 */

import { NextResponse, type NextRequest } from "next/server";

import { PAGE_PATH } from "./i18n/page-path";
import { contentSecurityPolicy, newNonce } from "./security/content-security-policy";

/** Whether a page is read before anybody opens it, which paints nothing. */
const ahead = (headers: Headers) => headers.has("next-router-prefetch") || headers.get("purpose") === "prefetch";

/** Adds the path, the nonce and the policy to the request, and the policy to the answer. */
export function proxy(request: NextRequest): NextResponse {
  const headers = new Headers(request.headers);
  headers.set(PAGE_PATH, request.nextUrl.pathname);
  if (ahead(headers)) return NextResponse.next({ request: { headers } });
  const nonce = newNonce();
  const policy = contentSecurityPolicy(nonce, process.env.NODE_ENV === "development", process.env["KAMPUS_STORAGE_PUBLIC_URL"] ?? null);
  headers.set("x-nonce", nonce);
  headers.set("content-security-policy", policy);
  const response = NextResponse.next({ request: { headers } });
  response.headers.set("content-security-policy", policy);
  return response;
}

/** Pages only: not the API nor the static files. */
export const config = { matcher: ["/((?!api/|_next/static|_next/image|kampus-icon.svg|favicon.ico).*)"] };
