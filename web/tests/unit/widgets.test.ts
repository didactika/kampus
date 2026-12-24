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

/** The widgets of a page: one that fails never takes the page with it, and each names its settings in its plugin. */

import { notFound } from "next/navigation";
import { isValidElement } from "react";
import { describe, expect, it, vi } from "vitest";

import type { Placement } from "../../src/api/types";
import { WidgetBoundary, WidgetFailed } from "../../src/features/layouts/WidgetBoundary";
import { renderWidgets } from "../../src/features/layouts/render-widgets";
import { optionName, settingName } from "../../src/i18n/names";
import type { WidgetPlugin } from "../../src/host/widget";

vi.mock("../../src/api/server", () => ({ serverApi: vi.fn(), optional: vi.fn() }));

/** A placement of a widget. */
const placed = (widget: string): Placement => ({ widget, x: 0, y: 0, w: 3, h: 2, pinned: false, locked: false, held: false, grows: false, settings: {}, permission: null });

/** The plugins of a page. */
const registry = (plugins: readonly WidgetPlugin[]) => Object.fromEntries(plugins.map((p) => [p.code, p]));

describe("the widgets of a page", () => {
  it("stay when one of them fails, which says so in its place", async () => {
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const plugins = registry([
      { code: "widget_fine", render: () => "fine" },
      { code: "widget_broken", render: () => Promise.reject(new Error("no answer")) },
    ]);
    const widgets = await renderWidgets(["widget_broken", "widget_fine", "widget_gone"].map(placed), { campus: "c" }, "en", 72, plugins);
    const kinds = widgets.map((w) => (isValidElement(w.node) ? w.node.type : w.node));
    expect(kinds).toEqual([WidgetFailed, WidgetBoundary, WidgetBoundary]);
    expect(said).toHaveBeenCalledOnce();
    said.mockRestore();
  });

  it("know the height of the rows of their page", async () => {
    const render = vi.fn(() => "fine");
    await renderWidgets([placed("widget_fine")], { campus: "c" }, "en", 48, registry([{ code: "widget_fine", render }]));
    expect(render).toHaveBeenCalledWith(expect.objectContaining({ size: { w: 3, h: 2, row: 48 } }));
  });

  it("leave a page that is not found to the page", async () => {
    const plugins = registry([{ code: "widget_lost", render: () => notFound() }]);
    await expect(renderWidgets([placed("widget_lost")], { campus: "c" }, "en", 72, plugins)).rejects.toThrow();
  });
});

describe("the settings of a widget", () => {
  it("are named by its plugin, and by their key when it does not", () => {
    const texts: Readonly<Record<string, string>> = { "widget_clock.setting.face": "Face", "widget_clock.choice.face.round": "Round" };
    const t = (key: string) => texts[key] ?? key;
    expect(settingName(t, "widget_clock.face", "face")).toBe("Face");
    expect(settingName(t, "widget_watch.face", "face")).toBe("face");
    expect(optionName(t, "widget_clock.face", "round")).toBe("Round");
    expect(optionName(t, "widget_clock.face", "square")).toBe("square");
  });
});
