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

/** Seeing a course or a category as another role: where it ends, the bar that tells it and the dialog that starts it. */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { ApiError } from "../../src/api/problem";
import type { NamedPlace, ViewAs, ViewAsRole } from "../../src/api/types";
import { NoteView } from "../../src/features/course/activity/NoteView";
import { MarkDone } from "../../src/features/course/MarkDone";
import { UploadField } from "../../src/features/files/UploadField";
import { standingOf, type Viewed } from "../../src/features/view-as/place";
import { ViewAsBar } from "../../src/features/view-as/ViewAsBar";
import { ViewAsDialog, type ViewAsDialogProps } from "../../src/features/view-as/ViewAsDialog";
import { ViewingProvider } from "../../src/features/view-as/Viewing";
import "./support/render";

const at = vi.hoisted(() => ({ path: "/courses/physics" }));
const router = vi.hoisted(() => ({ push: vi.fn(), refresh: vi.fn() }));
const api = vi.hoisted(() => vi.fn());

vi.mock("next/navigation", () => ({ useRouter: () => router, usePathname: () => at.path }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string, values?: object) => (values ? `${key} ${JSON.stringify(values)}` : key), time: (iso: string) => iso }) }));
vi.mock("../../src/api/browser", () => ({ browserApi: api }));

const LEARNER: ViewAsRole = { id: "r-learner", short_name: "learner", template: "learner" };
const TEACHER: ViewAsRole = { id: "r-teacher", short_name: "teacher", template: "teacher" };
const COURSE: NamedPlace = { scope: "s-physics", course: "physics", category: null, name: "Physics I", seen: true, enters: true };
const CATEGORY: NamedPlace = { scope: "s-science", course: null, category: "science", name: "Science", seen: true, enters: true };

/** What is seen as a learner, for an hour from now. */
function seen(place: NamedPlace | null, more: Partial<ViewAs> = {}): Viewed {
  const view: ViewAs = { id: "v-1", scope: place?.scope ?? "s-campus", kind: !place ? "campus" : place.course ? "course" : "category", role: LEARNER, started_at: new Date().toISOString(), expires_at: new Date(Date.now() + 3_600_000).toISOString(), ...more };
  return { view, place };
}

const text = () => document.body.textContent ?? "";
const press = (name: string) => act(async () => [...document.querySelectorAll("button")].find((button) => button.textContent?.includes(name))!.click());
const ENDED = ["/access/scopes/s-physics/view-as", { method: "DELETE" }];

let root: Root;
const draw = (inside: React.ReactNode) => act(async () => root.render(<ToastProvider closeLabel="Close">{inside}</ToastProvider>));

beforeEach(() => {
  document.body.replaceChildren();
  at.path = "/courses/physics";
  window.history.replaceState(null, "", at.path);
  for (const mock of [router.push, router.refresh, api]) mock.mockReset();
  api.mockResolvedValue(undefined);
  root = createRoot(document.body.appendChild(document.createElement("div")));
});
afterEach(async () => {
  await act(async () => root.unmount());
  vi.useRealTimers();
});

describe("an activity seen as another role", () => {
  const activity = (viewing: boolean) => (
    <ViewingProvider viewing={viewing}>
      <NoteView module="reading" state={null} />
      <MarkDone module="reading" title="Read me" marked={false} />
      <UploadField area="activity_task.answers" scope="s-physics" label="Your answer" onUploaded={() => undefined} />
    </ViewingProvider>
  );
  const disabled = () => [...document.querySelectorAll("button")].map((button) => button.disabled);

  it("is not visited, marked nor sent anything, and says why", async () => {
    await draw(activity(true));
    expect(api).not.toHaveBeenCalled();
    expect(disabled()).toEqual([true, true]);
    expect(text()).toContain("error.viewing");
  });

  it("is what it always was for whoever sees it as themselves", async () => {
    await draw(activity(false));
    expect(api.mock.calls).toEqual([["/progress/course-modules/reading/views", { method: "POST" }]]);
    expect(disabled()).toEqual([false, false]);
    expect(text()).not.toContain("error.viewing");
  });
});

describe("where it ends", () => {
  it("is every page of the course for a course", () => {
    expect(standingOf(seen(COURSE), "/courses/physics")).toBe("inside");
    expect(standingOf(seen(COURSE), "/courses/physics/activities/reading")).toBe("inside");
    expect(standingOf(seen(COURSE), "/courses/physics-2")).toBe("outside");
    expect(standingOf(seen(COURSE), "/courses")).toBe("outside");
    expect(standingOf(seen(COURSE), "/")).toBe("outside");
  });

  it("is the catalogue and its courses for a category, and nowhere for the campus", () => {
    expect(standingOf(seen(CATEGORY), "/courses")).toBe("inside");
    expect(standingOf(seen(CATEGORY), "/courses/physics")).toEqual({ course: "physics" });
    expect(standingOf(seen(CATEGORY), "/admin/courses")).toBe("outside");
    expect(standingOf(seen(null), "/account")).toBe("inside");
  });
});

describe("the bar", () => {
  it("shows nothing while nothing is seen as another role", async () => {
    await draw(<ViewAsBar viewed={null} />);
    expect(document.querySelector("[role=region]")).toBeNull();
  });

  it("tells the place, the role and the end, and leaves", async () => {
    const viewed = seen(COURSE);
    await draw(<ViewAsBar viewed={viewed} />);
    expect(text()).toContain('viewas.as {"place":"Physics I","role":"learner"}');
    expect(text()).toContain(viewed.view.expires_at);
    expect(text()).not.toContain("viewas.unseen");
    expect(api).not.toHaveBeenCalled();
    await press("viewas.leave");
    expect(api).toHaveBeenCalledExactlyOnceWith(...ENDED);
    expect(router.refresh).toHaveBeenCalledOnce();
    expect(text()).toContain("viewas.left");
  });

  it("says that the role does not see the place, or is not let in", async () => {
    await draw(<ViewAsBar viewed={seen({ ...COURSE, seen: false, enters: false })} />);
    expect(text()).toContain("viewas.unseen");
    await draw(<ViewAsBar viewed={seen({ ...COURSE, enters: false })} />);
    expect(text()).toContain("viewas.kept");
  });

  it("ends when the person goes somewhere else, and not before", async () => {
    const viewed = seen(COURSE);
    await draw(<ViewAsBar viewed={viewed} />);
    at.path = "/courses/physics/grades";
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).not.toHaveBeenCalled();
    at.path = "/messages";
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).toHaveBeenCalledExactlyOnceWith(...ENDED);
    expect(router.refresh).toHaveBeenCalledOnce();
  });

  it("asks where a course is when a category is seen", async () => {
    const places: Record<string, unknown> = { "/courses/courses/physics": { scope: "s-physics" }, "/access/scopes/s-physics/path": [{ id: "s-physics" }, { id: "s-science" }], "/courses/courses/history": { scope: "s-history" }, "/access/scopes/s-history/path": [{ id: "s-history" }, { id: "s-arts" }] };
    api.mockImplementation(async (path: string) => places[path]);
    const viewed = seen(CATEGORY);
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).not.toHaveBeenCalledWith("/access/scopes/s-science/view-as", expect.anything());
    at.path = "/courses/history";
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).toHaveBeenLastCalledWith("/access/scopes/s-science/view-as", { method: "DELETE" });
  });

  it("ends when its time runs out, though the server ended it first", async () => {
    vi.useFakeTimers();
    api.mockRejectedValue(new ApiError(404, "access.view_as_not_found"));
    await draw(<ViewAsBar viewed={seen(COURSE)} />);
    await act(async () => vi.advanceTimersByTimeAsync(3_599_000));
    expect(api).not.toHaveBeenCalled();
    await act(async () => vi.advanceTimersByTimeAsync(2_000));
    expect(router.refresh).toHaveBeenCalledOnce();
    expect(text()).toContain("viewas.over");
  });

  it("is told by another tab, which does not end it for being elsewhere", async () => {
    at.path = "/messages";
    window.history.replaceState(null, "", at.path);
    await draw(<ViewAsBar viewed={null} />);
    const other = new BroadcastChannel("kampus-view-as");
    other.postMessage(null);
    await vi.waitFor(() => expect(router.refresh).toHaveBeenCalledOnce());
    other.close();
    const viewed = seen(COURSE);
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).not.toHaveBeenCalled();
    at.path = "/calendar";
    await draw(<ViewAsBar viewed={viewed} />);
    expect(api).toHaveBeenCalledExactlyOnceWith(...ENDED);
  });
});

describe("the dialog", () => {
  const place = { scope: "s-physics", name: "Physics I", home: "/courses/physics" };
  const open = (more: Partial<ViewAsDialogProps> = {}) => draw(<ViewAsDialog open place={place} onClose={vi.fn()} {...more} />);
  const send = () => act(async () => document.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));

  it("offers the roles the person may see it as, learners first, and starts at its page", async () => {
    api.mockResolvedValueOnce([{ ...TEACHER, short_name: "assistant" }, LEARNER]);
    await open();
    expect(api).toHaveBeenCalledExactlyOnceWith("/access/scopes/s-physics/view-as");
    await send();
    expect(api).toHaveBeenLastCalledWith("/access/scopes/s-physics/view-as", { method: "POST", body: { role: LEARNER.id } });
    expect(router.push).toHaveBeenCalledWith("/courses/physics");
    expect(router.refresh).toHaveBeenCalled();
  });

  it("takes the role of a participant, without asking anything about them", async () => {
    await open({ participant: { name: "Lea", role: TEACHER } });
    expect(api).not.toHaveBeenCalled();
    expect(text()).toContain('viewas.participant {"name":"Lea","role":"teacher"}');
    await send();
    expect(api).toHaveBeenCalledExactlyOnceWith("/access/scopes/s-physics/view-as", { method: "POST", body: { role: TEACHER.id } });
  });

  it("asks for the password when the sign-in is not recent, and goes on", async () => {
    await open({ participant: { name: "Lea", role: LEARNER } });
    api.mockRejectedValueOnce(new ApiError(403, "access.step_up_required"));
    await send();
    expect(text()).toContain("stepup.title");
    expect(router.push).not.toHaveBeenCalled();
    const password = document.querySelector<HTMLInputElement>('input[name="password"]')!;
    password.value = "a long password";
    await act(async () => password.form!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(api).toHaveBeenCalledWith("/identity/auth/step-up", { method: "POST", body: { password: "a long password" } });
    expect(router.push).toHaveBeenCalledWith("/courses/physics");
  });

  it("says so when there is no role to see it as", async () => {
    api.mockResolvedValueOnce([]);
    await open();
    expect(text()).toContain("viewas.none");
    await send();
    expect(api).toHaveBeenCalledOnce();
  });
});
