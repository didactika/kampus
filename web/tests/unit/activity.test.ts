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

/** The page of an activity: what a person still needs in words, and a type that fails or is not here. */

import { notFound } from "next/navigation";
import { isValidElement } from "react";
import { describe, expect, it, vi } from "vitest";

import type { ActivityState, CourseModule, Requirement } from "../../src/api/types";
import { stateOn } from "../../src/features/course/activity/activity-data";
import { TYPES } from "../../src/features/course/activity/open-activity";
import { pagesOf, renderActivity, renderActivityPage } from "../../src/features/course/activity/render-activity";
import { type Names, requirementText } from "../../src/features/course/activity/requirements";
import { typeIcon, typeName } from "../../src/features/course/builder/types";
import { listed } from "../../src/features/course/course-data";
import { WidgetBoundary, WidgetFailed } from "../../src/features/layouts/WidgetBoundary";
import { EmptyState } from "../../src/features/shell/EmptyState";
import { activityHref, type ActivityPage, type ActivityPageProps, type ActivityPlugin, type ActivityProps, RESERVED_PAGES } from "../../src/host/activity";
import { TEXTS as EN } from "../../src/i18n/generated/en";
import { translatorOf } from "../../src/i18n/translator";

const t = translatorOf("en", { ...EN, "activity_poll.voted.condition": "Vote at least {times} times." });
const names: Names = { modules: { m1: "Read me" }, groups: {}, records: { r1: "Exam" } };

/** A condition of a kind. */
const leaf = (kind: string, params: unknown): Requirement => ({ operator: "leaf", children: [], kind, params, met: false }) as Requirement;

/** The words of a condition. */
const words = (kind: string, params: unknown) => requirementText(t, leaf(kind, params), names, (iso) => iso.slice(0, 10));

describe("what a person still needs to open an activity", () => {
  it("names what each condition refers to", () => {
    expect(words("progress.state", { module: "m1", state: "done" })).toBe("Complete Read me.");
    expect(words("records.grade", { record: "r1", min: "50", max: null })).toBe("Have at least 50 % in Exam.");
    expect(words("activities.date", { opens_at: "2030-01-02T00:00:00Z", closes_at: "2030-02-03T00:00:00Z" })).toBe("Available from 2030-01-02. Available until 2030-02-03.");
    expect(words("activities.profile", { field: "language_code", operator: "is", value: "es" })).toBe("In the profile, Language: Equal to es");
  });

  it("does not tell the name of what the person may not see", () => {
    expect(words("progress.state", { module: "hidden", state: "passed" })).toBe("Pass another activity of the course.");
    expect(words("activities.group", { group: "g9", group_set: null })).toBe("Belong to a group that has access.");
  });

  it("is told by the plugin of a kind, and in general by none", () => {
    expect(words("activity_poll.voted", { times: 2 })).toBe("Vote at least 2 times.");
    expect(words("local_rank.level", { level: 3 })).toBe("A condition set by the teaching staff.");
    expect(words("progress.state", null)).toBe("A condition that can no longer be met. Contact the teaching staff.");
  });
});

describe("the view of an activity", () => {
  const props = (type: string) => ({ module: { type }, asked: { q: "ana" } }) as unknown as ActivityPageProps;
  const registry: Readonly<Record<string, ActivityPlugin>> = {
    activity_poll: { code: "activity_poll", render: () => "a question" },
    activity_broken: { code: "activity_broken", render: () => Promise.reject(new Error("no answer")) },
    activity_lost: { code: "activity_lost", render: () => notFound() },
  };
  const kindOf = async (type: string) => {
    const node = await renderActivity(registry, props(type), t);
    return isValidElement(node) ? node.type : node;
  };

  it("fails in its place, and says when the client does not have its type", async () => {
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(await kindOf("activity_poll")).toBe(WidgetBoundary);
    expect(await kindOf("activity_broken")).toBe(WidgetFailed);
    expect(await kindOf("activity_gone")).toBe(EmptyState);
    expect(said).toHaveBeenCalledOnce();
    said.mockRestore();
  });

  it("is told what its address asks", async () => {
    const render = vi.fn(() => "a question");
    await renderActivity({ activity_poll: { code: "activity_poll", render } }, props("activity_poll"), t);
    expect(render).toHaveBeenCalledWith(expect.objectContaining({ asked: { q: "ana" } }));
  });

  it("leaves an activity that is not found to the page", async () => {
    await expect(renderActivity(registry, props("activity_lost"), t)).rejects.toThrow();
  });
});

describe("the pages of its own of an activity", () => {
  const page = (code: string, offered: ActivityPage["offered"]): ActivityPage => ({ code, label: `activity_poll.page.${code}`, icon: "inbox", offered, render: ({ asked }) => `asked ${String(asked["q"])}` });
  const own = page("submissions", ({ state }) => state === null);
  const registry: Readonly<Record<string, ActivityPlugin>> = {
    activity_poll: { code: "activity_poll", render: () => "a question", pages: [own, page("questions", () => Promise.resolve(true)), page("unsure", () => Promise.reject(new Error("no answer")))] },
    activity_plain: { code: "activity_plain", render: () => "nothing more" },
  };
  const props = (type: string, state: ActivityState["state"] | null) => ({ module: { type }, state }) as unknown as ActivityProps;
  const codes = async (type: string, state: ActivityState["state"] | null = null) => (await pagesOf(registry, props(type, state))).map((one) => one.code);

  it("are offered in the order of the plugin to whom it says, and never when it cannot tell", async () => {
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    expect(await codes("activity_poll")).toEqual(["submissions", "questions"]);
    expect(await codes("activity_poll", "done")).toEqual(["questions"]);
    expect(await codes("activity_plain")).toEqual([]);
    expect(await codes("activity_gone")).toEqual([]);
    expect(said).toHaveBeenCalledTimes(2);
    said.mockRestore();
  });

  it("are told what their address asks, and fail in their place", async () => {
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const asked = { ...props("activity_poll", null), asked: { q: "ana" } } as ActivityPageProps;
    const render = vi.fn(own.render);
    expect(await renderActivityPage({ ...own, render }, asked, t)).toMatchObject({ type: WidgetBoundary });
    expect(render).toHaveBeenCalledWith(expect.objectContaining({ asked: { q: "ana" } }));
    expect(await renderActivityPage({ ...own, render: () => Promise.reject(new Error("no answer")) }, asked, t)).toMatchObject({ type: WidgetFailed });
    await expect(renderActivityPage({ ...own, render: () => notFound() }, asked, t)).rejects.toThrow();
    said.mockRestore();
  });

  it("have an address under that of the activity that no page of the client takes", () => {
    expect(activityHref("c1", "m1")).toBe("/courses/c1/activities/m1");
    expect(activityHref("c1", "m1", "submissions")).toBe("/courses/c1/activities/m1/submissions");
    for (const { code: type, pages = [] } of Object.values(TYPES)) {
      const taken = pages.map((one) => one.code);
      expect(new Set(taken).size, type).toBe(taken.length);
      for (const one of taken) {
        expect(one, type).toMatch(/^[a-z][a-z0-9-]*$/);
        expect(RESERVED_PAGES, type).not.toContain(one);
      }
    }
  });
});

describe("a type of activity", () => {
  it("has the name of its plugin and the icon it declares", () => {
    const texts = translatorOf("en", { "activity_poll.name": "Poll", "activities.page.type": "Page" });
    expect(typeName(texts, { code: "activity_poll", summary: "One question" })).toBe("Poll");
    expect(typeName(texts, { code: "activities.page", summary: "A page of text" })).toBe("Page");
    expect(typeName(texts, { code: "activity_quiz", summary: "A quiz" })).toBe("A quiz");
    expect(typeName(texts, undefined)).toBe("activity.type.gone");
    expect(typeIcon({ icon: "ballot" })).toBe("ballot");
    expect(typeIcon(undefined)).toBe("extension");
  });
});

describe("the state of a person on an activity", () => {
  const done = [{ course_module: "m1", state: "done" }] as ActivityState[];

  it("is what they have done, or that they have not started", () => {
    expect(stateOn("m1", done, ["m1", "m2"])).toBe("done");
    expect(stateOn("m2", done, ["m1", "m2"])).toBe("not_started");
  });

  it("is none for an activity that asks for nothing, nor for whoever keeps no progress", () => {
    expect(stateOn("m1", done, [])).toBeNull();
    expect(stateOn("m1", null, ["m1"])).toBeNull();
  });
});

describe("what the page of a course lists", () => {
  it("leaves out an activity kept out of it, and keeps each section in its place", () => {
    const module = (id: string, on_course_page: boolean) => ({ id, on_course_page }) as CourseModule;
    expect(listed([[module("m1", true), module("m2", false)], [module("m3", false)]]).map((list) => list.map((m) => m.id))).toEqual([["m1"], []]);
  });
});
