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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The administration of plugins: how each is told, why a package is refused, and what is sent when one is accepted or removed. */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { ApiError } from "../../src/api/problem";
import type { PluginDetail, PluginInfo } from "../../src/api/types";
import { refusalOf } from "../../src/features/admin/plugins/InstallDialog";
import { PluginPage } from "../../src/features/admin/plugins/PluginPage";
import { PluginsList } from "../../src/features/admin/plugins/PluginsList";
import { byType, capabilityWords, needsReview, pluginIcon, pluginName, standingOf } from "../../src/features/admin/plugins/words";
import { translatorOf } from "../../src/i18n/translator";
import en from "../../../crates/plugins/web/strings/en.json";
import "./support/render";

const router = vi.hoisted(() => ({ refresh: vi.fn(), push: vi.fn() }));
const api = vi.hoisted(() => ({ browserApi: vi.fn() }));
const i18n = vi.hoisted(() => ({ now: {} as Record<string, unknown> }));

vi.mock("next/navigation", () => ({ useRouter: () => router, useSearchParams: () => new URLSearchParams(window.location.search) }));
vi.mock("../../src/api/browser", () => api);
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => i18n.now }));

vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });

const t = translatorOf("en", { ...en, "widget_text.name": "Text", "widget_text.about": "A heading and free text", "error.generic": "It failed" });
i18n.now = { t, language: "en", number: String, date: (at: string) => `at ${at}`, relative: (at: string) => `ago ${at}`, calendarDay: String };

/** A plugin installed from a package. */
const installed: PluginInfo = { component: "local_minutes", kind: "installed", type: "local", version: "1.0.0", state: "enabled", reason: null, problem: null, waiting: null, publisher: "org.example", signed: true, name: { en: "Minutes", es: "Actas" }, about: { en: "Minutes of meetings" }, icon: null, symbol: null };
/** A plugin the campus was built with. */
const native: PluginInfo = { ...installed, component: "widget_text", kind: "native", type: "widget", publisher: null, signed: false, name: {}, about: {} };
/** Everything there is to know of the installed one. */
const detail: PluginDetail = { ...installed, id: "org.example.minutes", license: "MIT", homepage: null, granted: [], next: null, tables: ["entry"], bytes: 16384, files: 2, failures: 0, settings: false, pages: ["index", "year"], installed_at: "2027-01-10T10:00:00Z" };
/** A version that waits. */
const next: NonNullable<PluginDetail["next"]> = {
  version: "1.1.0",
  digest: "ab12",
  signed: true,
  asks: [
    { capability: "http:api.example.org", risk: "high", because: "Sends the minutes.", granted: false },
    { capability: "storage", risk: "low", because: "Keeps them.", granted: true },
  ],
  tables: ["vote"],
  uploaded_at: "2027-01-11T10:00:00Z",
};

let place: HTMLElement;
let root: Root;

const draw = (page: React.ReactNode) => act(async () => root.render(<ToastProvider closeLabel="Close">{page}</ToastProvider>));
const button = (text: string, within: ParentNode = document) => [...within.querySelectorAll<HTMLButtonElement>("button, [role=menuitem]")].find((one) => (one.textContent || one.getAttribute("aria-label"))?.includes(text));
const press = (text: string, within?: ParentNode) => act(async () => button(text, within)!.click());

/** Writes in a field. */
const write = (field: HTMLInputElement, value: string) =>
  act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, value);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });

beforeEach(() => {
  vi.clearAllMocks();
  window.history.replaceState(null, "", "/");
  place = document.body.appendChild(document.createElement("div"));
  root = createRoot(place);
});

afterEach(async () => {
  await act(async () => root.unmount());
  place.remove();
});

describe("how a plugin is told", () => {
  it("has the name it brings in the language, then in English, and the one of the client when it is built with the campus", () => {
    expect(pluginName(t, "es", installed)).toBe("Actas");
    expect(pluginName(t, "fr", installed)).toBe("Minutes");
    expect(pluginName(t, "es", native)).toBe("Text");
  });

  it("has the icon it says of what it adds when it draws none", () => {
    expect(pluginIcon({ ...native, symbol: "notes" })).toBe("notes");
    expect(pluginIcon(native)).toBe("extension");
  });

  it("goes with those of its type, the types that are looked for the most first and the others after them", () => {
    const groups = byType([installed, { ...native, component: "report_marks", type: "report" }, native, { ...native, component: "activity_quiz", type: "activity" }, { ...native, component: "widget_a" }]);
    expect(groups.map((group) => [group.type, group.plugins.length])).toEqual([["activity", 1], ["widget", 2], ["local", 1], ["report", 1]]);
  });

  it("stands where it matters to whoever looks after it", () => {
    expect(standingOf(installed)).toBe("enabled");
    expect(standingOf({ ...installed, problem: "plugins.package_changed" })).toBe("stopped");
    expect(standingOf({ ...installed, state: "disabled", reason: "failures" })).toBe("failing");
    expect(standingOf({ ...installed, state: "disabled", reason: "administrator" })).toBe("disabled");
    expect(standingOf({ ...native, problem: "plugins.name_taken" })).toBe("enabled");
  });

  it("asks for a look when something waits or does not run, and not when somebody disabled it", () => {
    expect([installed, native, { ...installed, state: "disabled" as const, reason: "administrator" as const }].some(needsReview)).toBe(false);
    for (const one of [{ waiting: "1.1.0" }, { problem: "plugins.name_taken" }, { state: "waiting" as const }, { state: "disabled" as const, reason: "failures" as const }]) expect(needsReview({ ...installed, ...one })).toBe(true);
  });

  it("asks in plain words, with the host it would reach", () => {
    expect(capabilityWords(t, "read:people").name).toBe("Read names of people");
    expect(capabilityWords(t, "http:api.example.org").name).toBe("Exchange data with api.example.org");
  });
});

describe("a package that is refused", () => {
  it("says why, with what is wrong for whoever makes it", () => {
    const older = refusalOf(t, new ApiError(409, "plugins.version_older", { installed: "2.0.0" }));
    expect(older).toEqual({ why: "Version 2.0.0 is installed, and this one is not newer.", detail: [] });
    const wrong = refusalOf(t, new ApiError(422, "plugins.manifest_invalid", { detail: "no texts in English" }, [{ field: "plugin.version", rule: "version" }]));
    expect(wrong.detail).toEqual(["plugin.version: version", "no texts in English"]);
  });

  it("is told in general words when nobody expected it", () => {
    expect(refusalOf(t, new ApiError(500, "db.failed")).why).toBe("It failed");
  });
});

describe("the list of plugins", () => {
  it("puts first the ones to look at, and keeps to what is written in its address", async () => {
    window.history.replaceState(null, "", "/?origin=native");
    await draw(<PluginsList plugins={[native, { ...installed, waiting: "1.1.0" }]} />);
    const [review, widgets, ...others] = [...place.querySelectorAll("ul")];
    expect(review!.textContent).toContain("Minutes");
    expect(review!.textContent).toContain("Version 1.1.0 to be reviewed");
    expect(widgets!.getAttribute("aria-label")).toBe("Widgets");
    expect(widgets!.textContent).toContain("Text");
    expect(others).toHaveLength(0);
  });
});

describe("a plugin", () => {
  it("is upgraded by accepting all it asks for, of the package that was read", async () => {
    api.browserApi.mockResolvedValue({});
    await draw(<PluginPage plugin={{ ...detail, waiting: "1.1.0", next }} tab="about" />);
    expect(place.textContent).toContain("Exchange data with api.example.org");
    expect(place.textContent).toContain("Reason given by the publisher: Sends the minutes.");
    expect(place.textContent).toContain("It will create one table");
    await press("Accept and update");
    expect(api.browserApi).toHaveBeenCalledExactlyOnceWith("/plugins/installations/local_minutes/grant", { method: "PUT", body: { digest: "ab12", capabilities: ["http:api.example.org", "storage"] } });
    expect(router.refresh).toHaveBeenCalled();
  });

  it("asks for the password when the last sign-in is too old, and goes on after it", async () => {
    api.browserApi.mockRejectedValueOnce(new ApiError(403, "access.step_up_required")).mockResolvedValue({});
    await draw(<PluginPage plugin={{ ...detail, state: "waiting", next }} tab="about" />);
    await press("Accept and install");
    await write(document.querySelector<HTMLInputElement>("input[name=password]")!, "secret");
    await act(async () => document.querySelector<HTMLInputElement>("input[name=password]")!.form!.requestSubmit());
    expect(api.browserApi.mock.calls.map(([path]) => path)).toEqual(["/plugins/installations/local_minutes/grant", "/identity/auth/step-up", "/plugins/installations/local_minutes/grant"]);
  });

  it("is removed once its name is written, and says what is lost", async () => {
    api.browserApi.mockResolvedValue(undefined);
    await draw(<PluginPage plugin={detail} tab="about" />);
    await press("More actions of Minutes");
    await press("Remove");
    const dialog = document.querySelector("[role=dialog]")!;
    expect(dialog.textContent).toContain("Its data (16 kB) and its files (2) will be deleted.");
    expect(button("Remove", dialog)!.disabled).toBe(true);
    await write(dialog.querySelector("input")!, "minutes ");
    await press("Remove", dialog);
    expect(api.browserApi).toHaveBeenCalledExactlyOnceWith("/plugins/installations/local_minutes?confirm=local_minutes", { method: "DELETE" });
    expect(router.push).toHaveBeenCalledWith("/admin/plugins");
  });

  it("built with the campus is only looked at", async () => {
    await draw(<PluginPage plugin={{ ...detail, ...native, id: null, tables: [], bytes: 0, files: 0, pages: [], installed_at: null }} tab="about" />);
    expect(place.querySelector("h1")!.textContent).toBe("Text");
    expect(place.querySelectorAll("button")).toHaveLength(0);
  });

  it("links the pages it has while it runs", async () => {
    await draw(<PluginPage plugin={detail} tab="about" />);
    expect([...place.querySelectorAll("a")].map((a) => a.getAttribute("href"))).toEqual(expect.arrayContaining(["/local/minutes", "/local/minutes/year"]));
  });
});
