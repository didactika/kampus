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
 * The API through the origin of the web client: the browser asks `/api/…` here and the request goes on to the API
 * the server is configured with at run time, with its body, its session cookie and the headers the API reads, and
 * the answer comes back as it was, cookies included. Bodies pass through as they arrive, whatever their size, so an
 * upload is never held in the memory of this server.
 */

import type { NextRequest } from "next/server";

/** The headers of a request the API reads. */
const FORWARDED = ["accept", "accept-language", "content-type", "content-length", "content-range", "cookie", "if-match", "if-none-match", "if-modified-since", "idempotency-key", "range", "if-range", "x-kampus", "origin", "user-agent", "x-forwarded-for"];

/** The headers of an answer that must not be copied, since this server sets them itself. */
const HOP = new Set(["connection", "keep-alive", "transfer-encoding", "content-encoding", "content-length"]);

/** What the browser reads when the API cannot be reached, as the API tells its own problems. */
const UNREACHABLE = { title: "unreachable", status: 502, code: "client.api_unreachable", params: {}, fields: [] };

/** What the browser reads for a path that is not one of the API. */
const MISSING = { title: "not found", status: 404, code: "client.not_found", params: {}, fields: [] };

/** The headers of a problem told by this server. */
const PROBLEM = { "Content-Type": "application/problem+json", "Cache-Control": "no-store" };

/** Passes a request on to the API. */
async function forward(request: NextRequest, { params }: { params: Promise<{ path: string[] }> }): Promise<Response> {
  const base = process.env["KAMPUS_API_URL"] ?? "http://localhost:8100";
  const { path } = await params;
  // A path that climbs would leave the API for something else its server answers.
  if (path.some((part) => part === "." || part === "..")) return Response.json(MISSING, { status: MISSING.status, headers: PROBLEM });
  const target = `${base}/api/${path.map(encodeURIComponent).join("/")}${request.nextUrl.search}`;
  const headers = new Headers();
  for (const name of FORWARDED) {
    const value = request.headers.get(name);
    if (value) headers.set(name, value);
  }
  const bodied = request.method !== "GET" && request.method !== "HEAD" && request.body !== null;
  const init: RequestInit & { duplex?: "half" } = {
    method: request.method,
    headers,
    redirect: "manual",
    cache: "no-store",
    // A person who leaves, or takes back an upload, stops it at the API too.
    signal: request.signal,
    // A request that may be sent again, to follow a redirect, keeps a copy of its body: one with neither redirect nor
    // window is sent once, so an upload of any size takes no memory here. Only reading answers with a redirect.
    ...(bodied ? { body: request.body, duplex: "half", redirect: "error", window: null } : {}),
  };
  let answer: Response;
  try {
    answer = await fetch(target, init);
  } catch (failure) {
    // Whoever left is not a failure; the rest is told to who runs the site, without what was searched for.
    if (!request.signal.aborted) console.error(`API unreachable: ${request.method} /api/${path.join("/")}:`, failure instanceof Error ? (failure.cause ?? failure) : failure);
    return Response.json(UNREACHABLE, { status: UNREACHABLE.status, headers: PROBLEM });
  }
  const out = new Headers();
  answer.headers.forEach((value, name) => {
    if (!HOP.has(name) && name !== "set-cookie") out.set(name, value);
  });
  for (const cookie of answer.headers.getSetCookie()) out.append("set-cookie", cookie);
  return new Response(answer.body, { status: answer.status, statusText: answer.statusText, headers: out });
}

export const GET = forward;
export const POST = forward;
export const PUT = forward;
export const PATCH = forward;
export const DELETE = forward;
export const HEAD = forward;
