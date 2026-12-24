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

/** What an installed plugin shows: drawn with the components of the campus, with its actions answered in place. */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import type { PluginActed, PluginShown } from "../../src/api/types";
import { ApiError } from "../../src/api/problem";
import { widgetSource } from "../../src/features/plugins/place";
import { PluginView } from "../../src/features/plugins/view/PluginView";
import "./support/render";

const router = vi.hoisted(() => ({ refresh: vi.fn(), push: vi.fn() }));
const api = vi.hoisted(() => ({ browserApi: vi.fn() }));
const viewing = vi.hoisted(() => ({ now: false }));

vi.mock("next/navigation", () => ({ useRouter: () => router }));
vi.mock("../../src/api/browser", () => api);
vi.mock("../../src/features/view-as/Viewing", () => ({ useViewing: () => viewing.now }));
vi.mock("../../src/i18n/I18nProvider", () => {
  const i18n = { t: (key: string, values?: object) => (values ? `${key} ${Object.values(values).join(" ")}` : key), language: "en", timeZone: "Europe/Madrid", number: String, date: (at: string) => `at ${at}`, relative: (at: string) => `ago ${at}`, calendarDay: (at: string) => `day ${at}` };
  return { useI18n: () => i18n };
});

vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });

const source = widgetSource({ kind: "customise.dashboard", scope: "s" }, { widget: "widget_board", x: 4, y: 0 });
/** What a plugin shows, with the elements as it writes them. */
const shows = (body: readonly object[], title?: string): PluginShown => ({ plugin: "Board", view: { version: 1, ...(title ? { title } : {}), body: body as PluginShown["view"]["body"] }, images: { a: "/api/v1/files/content/a" } });

let place: HTMLElement;
let root: Root;

/** Draws what a plugin shows. */
async function draw(shown: PluginShown) {
  await act(async () => root.render(<ToastProvider closeLabel="Close"><PluginView shown={shown} source={source} widget /></ToastProvider>));
}

/** Presses the button with a text. */
async function press(text: string, within: ParentNode = document) {
  const button = [...within.querySelectorAll("button")].find((one) => one.textContent?.includes(text));
  await act(async () => button!.click());
}

/** Writes in the field with a label. */
async function write(label: string, value: string) {
  const id = [...place.querySelectorAll("label")].find((one) => one.textContent?.startsWith(label))!.htmlFor;
  const field = document.getElementById(id) as HTMLInputElement;
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, value);
    field.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

beforeEach(() => {
  vi.clearAllMocks();
  viewing.now = false;
  place = document.body.appendChild(document.createElement("div"));
  root = createRoot(place);
});

afterEach(async () => {
  await act(async () => root.unmount());
  place.remove();
});

describe("what a plugin shows", () => {
  it("is drawn by the campus, which says who shows it and never reads its texts as markup", async () => {
    await draw(shows([
      { kind: "text", text: "<img src=x onerror=alert(1)>" },
      { kind: "image", file: "a", alt: "A photo" },
      { kind: "image", file: "b", alt: "A lost photo" },
      { kind: "facts", items: [{ label: "Since", value: { kind: "day", on: "2027-01-31" } }] },
      { kind: "table", label: "People", columns: [{ label: "Name" }, { label: "Hours", figures: true }], rows: [[{ kind: "text", text: "Lea" }, { kind: "number", value: 3 }]] },
    ], "Notes"));
    expect(place.querySelector("h2")!.textContent).toBe("Notes");
    expect(place.textContent).toContain("<img src=x onerror=alert(1)>");
    expect([...place.querySelectorAll("img")].map((image) => image.getAttribute("src"))).toEqual(["/api/v1/files/content/a"]);
    expect(place.textContent).toContain("A lost photo");
    expect(place.textContent).toContain("day 2027-01-31T00:00:00Z");
    expect(place.querySelector("tbody th")!.textContent).toBe("Lea");
    expect(place.textContent).toContain("plugins.view.by Board");
  });

  it("opens another site apart and says which", async () => {
    await draw(shows([{ kind: "link", text: "Guide", to: "https://example.org/guide" }, { kind: "link", text: "Courses", to: "/courses" }]));
    const [other, own] = [...place.querySelectorAll("a")];
    expect(other!.getAttribute("rel")).toContain("noopener");
    expect(other!.textContent).toContain("example.org");
    expect(own!.getAttribute("target")).toBeNull();
  });
});

describe("an action of a plugin", () => {
  it("tells where it was pressed and shows what it answers", async () => {
    const answer: PluginActed = { shown: shows([{ kind: "text", text: "Two" }]), message: { tone: "success", text: "Saved" }, go_to: "/courses" };
    api.browserApi.mockResolvedValue(answer);
    await draw(shows([{ kind: "text", text: "One" }, { kind: "button", text: "Add", press: { action: "add", input: { by: 1 } } }]));
    await press("Add");
    const [address, { body }] = api.browserApi.mock.calls[0]!;
    expect(address).toBe("/plugins/widgets/widget_board/actions/add");
    expect(body).toEqual({ place: { page: "customise.dashboard", scope: "s", x: 4, y: 0, language: "en", time_zone: "Europe/Madrid" }, input: { by: 1 } });
    expect(place.textContent).toContain("Two");
    expect(place.textContent).not.toContain("One");
    expect(document.body.textContent).toContain("Saved");
    expect(router.push).toHaveBeenCalledWith("/courses");
  });

  it("asks first when the plugin says so", async () => {
    api.browserApi.mockResolvedValue({ shown: null, message: null, go_to: null });
    await draw(shows([{ kind: "button", text: "Clear", weight: "danger", press: { action: "clear" }, confirm: { title: "Clear it?", text: "Nothing stays." } }]));
    await press("Clear");
    expect(api.browserApi).not.toHaveBeenCalled();
    await press("Clear", document.querySelector('[role="dialog"]')!);
    expect(api.browserApi).toHaveBeenCalledOnce();
  });

  it("cannot be run while the page is seen as another role", async () => {
    viewing.now = true;
    await draw(shows([{ kind: "button", text: "Add", press: { action: "add" } }]));
    expect(place.querySelector("button")!.disabled).toBe(true);
  });
});

describe("a form of a plugin", () => {
  const form = [{ kind: "form", submit: "Save", press: { action: "save", input: "extra" }, fields: [
    { name: "title", label: "Title", required: true, input: { type: "line", max: 50 } },
    { name: "hours", label: "Hours", input: { type: "number" } },
    { name: "starts", label: "Starts", input: { type: "moment", value: "2027-01-10T09:00:00Z" } },
    { name: "open", label: "Open", input: { type: "switch", value: true } },
  ] }];

  it("is not sent with what it needs left empty, and then with a value of its kind for each field", async () => {
    api.browserApi.mockResolvedValue({ shown: null, message: null, go_to: null });
    await draw(shows(form));
    await press("Save");
    expect(api.browserApi).not.toHaveBeenCalled();
    expect(place.textContent).toContain("field.rule.required");
    await write("Title", "First");
    await write("Hours", "2.5");
    await press("Save");
    expect(api.browserApi.mock.calls[0]![1].body.input).toEqual({ input: "extra", values: { title: "First", hours: 2.5, starts: "2027-01-10T09:00:00.000Z", open: true } });
    expect([...place.querySelectorAll("input")].every((input) => !input.name)).toBe(true);
  });

  it("keeps what was written when the plugin finds something wrong, and says it under its field", async () => {
    api.browserApi.mockRejectedValue(new ApiError(422, "plugins.refused", {}, [{ field: "title", rule: "repeated" }]));
    await draw(shows(form));
    await write("Title", "First");
    await press("Save");
    expect(place.textContent).toContain("field.rule.other");
    expect(place.querySelector("input")!.value).toBe("First");
  });
});
