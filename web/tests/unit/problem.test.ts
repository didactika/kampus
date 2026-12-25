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

/** What the client understands and says of an answer the API refuses. */

import { afterEach, describe, expect, it, vi } from "vitest";

import { browserApi, versioned } from "../../src/api/browser";
import { each } from "../../src/api/each";
import { Cancelled, explain, fieldProblems } from "../../src/api/explain";
import { ApiError, answer, isAbsent, statusOf } from "../../src/api/problem";
import { translator } from "../../src/i18n/bundles";

const t = translator("en");

afterEach(() => vi.unstubAllGlobals());

describe("an answer of the API", () => {
  it("gives its problem with the fields that fail", async () => {
    const refused = Response.json({ code: "courses.invalid", params: { max: "5" }, fields: [{ field: "name", rule: "required" }] }, { status: 422 });
    await expect(answer(refused)).rejects.toMatchObject({ status: 422, code: "courses.invalid", params: { max: "5" }, fields: [{ field: "name", rule: "required" }] });
  });

  it("is still a problem when a proxy answers with a page", async () => {
    await expect(answer(new Response("<html>Bad gateway</html>", { status: 502 }))).rejects.toMatchObject({ status: 502, code: "unknown", fields: [] });
    await expect(answer(new Response("", { status: 200 }))).resolves.toBeUndefined();
  });

  it("is a failure of its own when the campus cannot be reached", async () => {
    vi.stubGlobal("fetch", () => Promise.reject(new TypeError("fetch failed")));
    await expect(browserApi("/courses")).rejects.toMatchObject({ status: 0 });
  });

  it("tells a page of the browser its status, whose message the server hides", () => {
    expect(statusOf({ digest: new ApiError(403, "access.denied").digest })).toBe(403);
    expect(statusOf({ digest: "1234567" })).toBeNull();
    expect(statusOf({})).toBeNull();
  });

  it("says something is not for the person only when it does, not when it failed", () => {
    expect([400, 403, 404].map((status) => isAbsent(new ApiError(status, "x")))).toEqual([true, true, true]);
    expect([0, 429, 500, 503].map((status) => isAbsent(new ApiError(status, "x")))).toEqual([false, false, false, false]);
  });

  it("is asked for with the version read", () => {
    expect(versioned(3)).toEqual({ "If-Match": '"3"' });
  });
});

describe("a failure told to the person", () => {
  it("uses the words of the place by code, then by status, then those said everywhere", () => {
    const taken = new ApiError(409, "groups.code_taken");
    expect(explain(t, taken, { "groups.code_taken": "Taken", "409": "Conflict" })).toBe("Taken");
    expect(explain(t, taken, { "409": "Conflict" })).toBe("Conflict");
    expect(explain(t, new ApiError(412, "x"))).toBe(t("error.conflict"));
    expect(explain(t, new ApiError(500, "x"), {}, "Could not save")).toBe("Could not save");
    expect(explain(t, new TypeError("x"))).toBe(t("error.generic"));
    expect(explain(t, new ApiError(409, "customise.feature_off"), {}, "Could not save")).toBe(t("error.feature_off"));
  });

  it("uses what whoever refused it says of it, also under the field when no other rule has words", () => {
    const own = (key: string) => (key === "activity_poll.refused.names_promised" ? "The votes were secret." : t(key));
    const refused = new ApiError(422, "activity_poll.names_promised", {}, [{ field: "settings.named", rule: "promised" }]);
    expect(explain(own, refused, {}, "Could not save")).toBe("The votes were secret.");
    expect(explain(own, refused, { "422": "Not valid" })).toBe("Not valid");
    expect(fieldProblems(own, refused)).toEqual({ "settings.named": "The votes were secret." });
    expect(fieldProblems(t, refused)).toEqual({ "settings.named": t("field.rule.other") });
  });

  it("says a second factor is asked for now, and not only that the session ended", () => {
    const demanded = new ApiError(401, "identity.second_factor_demanded");
    expect(explain(t, demanded)).toBe(t("error.second_factor"));
    expect(explain(t, demanded, { "401": "Wrong password" })).toBe(t("error.second_factor"));
    expect(explain(t, new ApiError(401, "identity.sign_in_required"))).toBe(t("error.session"));
  });

  it("says nothing of what the person gave up", () => {
    expect(explain(t, new Cancelled())).toBeNull();
  });

  it("tells what is wrong with each field, once for each rule", () => {
    const failure = new ApiError(422, "x", {}, [
      { field: "name", rule: "required" },
      { field: "code", rule: "max_length" },
      { field: "code", rule: "code" },
      { field: "other", rule: "never_seen" },
    ]);
    expect(fieldProblems(t, failure)).toEqual({
      name: t("field.rule.required"),
      code: `${t("field.rule.max_length")} ${t("field.rule.code")}`,
      other: t("field.rule.other"),
    });
  });
});

describe("the same request for several", () => {
  it("goes on after one that fails, a few at a time, and gives those that failed in order", async () => {
    let running = 0;
    let most = 0;
    const over: number[] = [];
    const failed = await each(
      [1, 2, 3, 4, 5, 6],
      async (n) => {
        running += 1;
        most = Math.max(most, running);
        await new Promise((done) => setTimeout(done, n % 2 ? 4 : 1));
        running -= 1;
        if (n % 3 === 0) throw new Error(String(n));
      },
      { atOnce: 2, onDone: (n) => over.push(n) },
    );
    expect(failed.map((one) => one.item)).toEqual([3, 6]);
    expect(most).toBe(2);
    expect(over).toEqual([1, 2, 3, 4, 5, 6]);
  });
});
