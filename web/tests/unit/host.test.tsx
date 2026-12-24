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

/** What the client offers plugins: the API with the session, files and the words of the campus. */

import { act } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ApiError, browserApi, explain, uploadFile, useTerms, versioned } from "../../src/host/client";
import { running } from "./support/render";

vi.mock("next/navigation", () => ({ useRouter: () => ({ refresh: vi.fn() }) }));
vi.mock("../../src/i18n/I18nProvider", () => ({
  useI18n: () => ({ language: "es", t: (key: string) => ({ "courses.section.term": "Sección" })[key] ?? key }),
}));

/** What the API was asked, answered with what is given for each address. */
function answering(answers: Readonly<Record<string, readonly [status: number, body: unknown]>>) {
  const asked = vi.fn((address: string, _init: RequestInit) => {
    const [status, body] = answers[address] ?? [404, { code: "not_found" }];
    return Promise.resolve(new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } }));
  });
  vi.stubGlobal("fetch", asked);
  return asked;
}

afterEach(() => vi.unstubAllGlobals());

describe("the client for a plugin", () => {
  it("asks the API with the session of the person, and changes only the version that was read", async () => {
    const asked = answering({ "/api/v1/widget_notes/notes/1": [200, { text: "Read" }] });
    await browserApi("/widget_notes/notes/1", { method: "PUT", body: { text: "Read" }, headers: versioned(3) });
    const [, init] = asked.mock.calls[0]!;
    expect(init).toMatchObject({ method: "PUT", credentials: "same-origin", body: '{"text":"Read"}', headers: { "X-Kampus": "1", "If-Match": '"3"' } });
  });

  it("tells what failed with the words of the plugin for what it expects", async () => {
    answering({ "/api/v1/widget_notes/notes": [409, { code: "widget_notes.full" }] });
    const failure = await browserApi("/widget_notes/notes", { method: "POST", body: {} }).catch((e: unknown) => e);
    expect(failure).toBeInstanceOf(ApiError);
    expect(explain((key) => key, failure, { "widget_notes.full": "There is no room for more notes." })).toBe("There is no room for more notes.");
  });

  it("opens an upload into the area of the plugin", async () => {
    const asked = answering({ "/api/v1/files/uploads": [422, { code: "files.too_large" }] });
    await expect(uploadFile(new File(["x"], "sea.png", { type: "image/png" }), { area: "widget_notes.pictures", scope: "s" }, () => undefined).done).rejects.toMatchObject({ code: "files.too_large" });
    expect(JSON.parse(String(asked.mock.calls[0]![1].body))).toEqual({ area: "widget_notes.pictures", scope: "s", name: "sea.png", media_type: "image/png", size: 1 });
  });

  it("says things with the words of the campus, and with those of the module until they are read", async () => {
    let answer!: (response: Response) => void;
    const asked = vi.fn((_address: string) => new Promise<Response>((resolve) => (answer = resolve)));
    vi.stubGlobal("fetch", asked);
    const terms = await running(() => useTerms("campus"), null);
    expect(asked.mock.calls[0]![0]).toBe("/api/v1/customise/scopes/campus/terms?language=es");
    expect(terms.now()("courses.section").singular).toBe("Sección");
    await act(async () => answer(new Response(JSON.stringify([{ code: "courses.section", singular: "Tema", plural: "Temas" }]), { headers: { "Content-Type": "application/json" } })));
    expect(terms.now()("courses.section")).toEqual({ singular: "Tema", plural: "Temas" });
  });
});
