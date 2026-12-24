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

/** Sending a file: what happens when the connection fails, and its size as a person reads it. */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { sizeText, uploadFile, uploadWords } from "../../src/features/files/upload";

/** An answer of the API to what is sent, or the connection failing. */
type Answer = "cut" | { readonly status: number; readonly body: unknown };

/** How far the API says an upload got. */
interface State {
  readonly received: boolean;
  readonly received_bytes: number;
}

/** The answer to an upload opened. */
const OPENED: Answer = { status: 201, body: { id: "u1", received: false, received_bytes: 0 } };

/** An API that answers what it is told, and remembers what it was sent and asked. */
function api(answers: Answer[], states: State[] = [], opened: Answer = OPENED) {
  const sent: { readonly range: string | undefined; readonly text: string }[] = [];
  const asked: string[] = [];
  vi.stubGlobal("fetch", async (url: string, init: RequestInit) => {
    const method = init.method ?? "GET";
    asked.push(`${method} ${url.replace("/api/v1/files", "")}`);
    if (method === "GET") return Response.json({ id: "u1", ...states.shift() });
    if (!url.endsWith("/uploads")) return Response.json({ id: "f1", name: "a.txt" }, { status: 201 });
    if (opened === "cut") throw new TypeError("cut");
    return Response.json(opened.body, { status: opened.status });
  });
  vi.stubGlobal(
    "XMLHttpRequest",
    class {
      status = 0;
      responseText = "";
      readonly upload: { onprogress?: (event: { lengthComputable: boolean; loaded: number; total: number }) => void } = {};
      onload?: () => void;
      onerror?: () => void;
      onabort?: () => void;
      private readonly headers: Record<string, string> = {};
      open() {}
      setRequestHeader(name: string, value: string) {
        this.headers[name] = value;
      }
      abort() {
        this.onabort?.();
      }
      async send(content: Blob) {
        sent.push({ range: this.headers["Content-Range"], text: await content.text() });
        this.upload.onprogress?.({ lengthComputable: true, loaded: content.size, total: content.size });
        const next = answers.shift() ?? "cut";
        if (next === "cut") return this.onerror?.();
        this.status = next.status;
        this.responseText = JSON.stringify(next.body);
        return this.onload?.();
      }
    },
  );
  return { sent, asked };
}

const ACCEPTED: Answer = { status: 200, body: {} };
const FILE = new Blob(["0123456789"], { type: "text/plain" });

/** Sends the file, each wait between attempts taken as passed; answers the file, or the code of the failure. */
async function outcome(onProgress: (share: number) => void = () => undefined): Promise<string> {
  let ended: string | null = null;
  void uploadFile(FILE, { area: "testing.docs", scope: "s1" }, onProgress, "a.txt").done.then(
    (file) => (ended = file.id),
    (failure: { code: string }) => (ended = failure.code),
  );
  await vi.waitUntil(async () => {
    await vi.advanceTimersByTimeAsync(20_000);
    return ended !== null;
  });
  return ended ?? "";
}

beforeEach(() => void vi.useFakeTimers({ toFake: ["setTimeout"] }));
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("a file being sent", () => {
  it("goes whole and is completed", async () => {
    const { sent, asked } = api([ACCEPTED]);
    expect(await outcome()).toBe("f1");
    expect(sent).toEqual([{ range: undefined, text: "0123456789" }]);
    expect(asked).toEqual(["POST /uploads", "POST /uploads/u1"]);
  });

  it("goes on from what arrived when the connection is cut", async () => {
    const shares: number[] = [];
    const { sent } = api(["cut", ACCEPTED], [{ received: false, received_bytes: 6 }]);
    expect(await outcome((share) => shares.push(share))).toBe("f1");
    expect(sent).toEqual([
      { range: undefined, text: "0123456789" },
      { range: "bytes 6-9/10", text: "6789" },
    ]);
    expect(shares.at(-1)).toBe(1);
  });

  it("starts over when nothing arrived", async () => {
    const { sent } = api(["cut", ACCEPTED], [{ received: false, received_bytes: 0 }]);
    expect(await outcome()).toBe("f1");
    expect(sent[1]).toEqual({ range: undefined, text: "0123456789" });
  });

  it.each([true, false])("is only completed when all of it had arrived and the answer was lost (accepted: %s)", async (received) => {
    const { sent, asked } = api(["cut"], [{ received, received_bytes: 10 }]);
    expect(await outcome()).toBe("f1");
    expect(sent).toHaveLength(1);
    expect(asked).toEqual(["POST /uploads", "GET /uploads/u1", "POST /uploads/u1"]);
  });

  it("asks again how far it got when it goes on from the wrong place", async () => {
    const elsewhere: Answer = { status: 409, body: { code: "files.upload_offset", params: { received_bytes: "8" } } };
    const { sent } = api(["cut", elsewhere, ACCEPTED], [
      { received: false, received_bytes: 4 },
      { received: false, received_bytes: 8 },
    ]);
    expect(await outcome()).toBe("f1");
    expect(sent.map((s) => s.range)).toEqual([undefined, "bytes 4-9/10", "bytes 8-9/10"]);
  });

  it("gives up in the end when the connection does not come back", async () => {
    const { sent } = api([], Array.from({ length: 20 }, () => ({ received: false, received_bytes: 3 })));
    expect(await outcome()).toBe("files.network");
    expect(sent.length).toBeGreaterThan(3);
    expect(sent.length).toBeLessThan(10);
  });

  it("is not sent again when it is refused for its size", async () => {
    const { sent } = api([{ status: 413, body: { code: "files.too_large", params: { max_size: "5" } } }]);
    expect(await outcome()).toBe("files.too_large");
    expect(sent).toHaveLength(1);
  });

  it("is not sent at all when the person has too much waiting, and says so", async () => {
    const { sent } = api([], [], { status: 409, body: { code: "files.too_many_pending" } });
    expect(await outcome()).toBe("files.too_many_pending");
    expect(sent).toHaveLength(0);
    expect(uploadWords((key) => key, "en")["files.too_many_pending"]).toBe("files.too_many_pending");
  });
});

describe("the size of a file", () => {
  it("is told in the largest unit that keeps it above one", () => {
    expect(sizeText(512, "en")).toBe("512 B");
    expect(sizeText(2.5 * 1024 * 1024, "en")).toBe("2.5 MB");
    expect(sizeText(5 * 1024 * 1024, "es")).toBe("5 MB");
  });
});
