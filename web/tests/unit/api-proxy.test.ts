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

/** The API asked through the origin of the client. */

import { createServer, type IncomingMessage, type Server } from "node:http";
import type { AddressInfo } from "node:net";

import { NextRequest } from "next/server";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";

import { GET, POST, PUT } from "../../src/app/api/[...path]/route";

/** What the API was asked last. */
let asked: { url: string; headers: IncomingMessage["headers"]; body: string } | null = null;
let api: Server;

beforeAll(async () => {
  api = createServer((request, response) => {
    let body = "";
    request.on("data", (part: Buffer) => (body += part.toString()));
    request.on("end", () => {
      asked = { url: request.url ?? "", headers: request.headers, body };
      response.setHeader("Set-Cookie", ["a=1; Path=/", "b=2; Path=/"]);
      response.setHeader("Content-Type", "application/json");
      response.end('{"ok":true}');
    });
  });
  await new Promise<void>((ready) => api.listen(0, "127.0.0.1", ready));
  vi.stubEnv("KAMPUS_API_URL", `http://127.0.0.1:${(api.address() as AddressInfo).port}`);
});

afterAll(() => {
  vi.unstubAllEnvs();
  api.close();
});

/** A request with its path as the router gives it. */
const ask = (path: string[], init?: ConstructorParameters<typeof NextRequest>[1]) => [new NextRequest(`http://campus.example.org/api/${path.join("/")}?q=a%20b`, init), { params: Promise.resolve({ path }) }] as const;

describe("a request to the API through the client", () => {
  it("goes on with its search and its session, and comes back with every cookie", async () => {
    const answer = await GET(...ask(["v1", "courses"], { headers: { cookie: "session=1", "x-secret": "no" } }));
    expect(answer.status).toBe(200);
    expect(asked?.url).toBe("/api/v1/courses?q=a%20b");
    expect(asked?.headers["cookie"]).toBe("session=1");
    expect(asked?.headers["x-secret"]).toBeUndefined();
    expect(answer.headers.getSetCookie()).toEqual(["a=1; Path=/", "b=2; Path=/"]);
  });

  it("passes a body on as it arrives", async () => {
    const parts = ["one ", "two ", "three"];
    const body = new ReadableStream<Uint8Array>({
      pull(stream) {
        const part = parts.shift();
        if (part === undefined) stream.close();
        else stream.enqueue(new TextEncoder().encode(part));
      },
    });
    const answer = await POST(...ask(["v1", "files"], { method: "POST", body, duplex: "half", headers: { "content-type": "text/plain" } }));
    expect(answer.status).toBe(200);
    expect(asked?.body).toBe("one two three");
  });

  it("says which part of a file it sends and which one it reads", async () => {
    await PUT(...ask(["v1", "files"], { method: "PUT", body: "rest", headers: { "content-range": "bytes 6-9/10" } }));
    expect(asked?.headers["content-range"]).toBe("bytes 6-9/10");
    await GET(...ask(["v1", "files"], { headers: { range: "bytes=4-", "if-range": '"a"' } }));
    expect(asked?.headers).toMatchObject({ range: "bytes=4-", "if-range": '"a"' });
  });

  it("never leaves the API", async () => {
    asked = null;
    expect((await GET(...ask(["v1", "..", "..", "metrics"]))).status).toBe(404);
    expect(asked).toBeNull();
  });

  it("is told as a problem when the API cannot be reached", async () => {
    const running = process.env["KAMPUS_API_URL"]!;
    vi.stubEnv("KAMPUS_API_URL", "http://127.0.0.1:1");
    const answer = await GET(...ask(["v1", "courses"]));
    vi.stubEnv("KAMPUS_API_URL", running);
    expect(answer.status).toBe(502);
    expect(await answer.json()).toMatchObject({ code: "client.api_unreachable" });
  });
});
