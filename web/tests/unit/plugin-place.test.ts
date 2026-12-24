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

/** Where what a plugin shows is asked for, and how a page waits for it. */

import { isValidElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { ApiError } from "../../src/api/problem";
import type { Placement } from "../../src/api/types";
import { LazyPluginView } from "../../src/features/plugins/LazyPluginView";
import { WidgetStandIn } from "../../src/features/plugins/WidgetStandIn";
import { installedWidget } from "../../src/features/plugins/InstalledWidget";
import { pageSource, viewIn } from "../../src/features/plugins/place";
import { renderWidgets } from "../../src/features/layouts/render-widgets";
import { translatorOf } from "../../src/i18n/translator";

const api = vi.hoisted(() => ({ serverApi: vi.fn(), optional: vi.fn() }));
vi.mock("../../src/api/server", () => api);
vi.mock("../../src/i18n/server", () => ({ requestI18n: async () => ({ language: "es", timeZone: "Europe/Madrid" }) }));

const placement: Placement = { widget: "widget_board", x: 4, y: 1, w: 3, h: 2, pinned: false, locked: false, held: false, grows: false, settings: { title: "Forged" }, permission: null };
const page = { kind: "courses.course", scope: "s" };
const size = { w: 3, h: 2 };

beforeEach(() => vi.resetAllMocks());

/** The component a part of a page is drawn with. */
const drawnWith = (node: unknown) => (isValidElement(node) ? node.type : node);

describe("a page of a plugin", () => {
  it("is asked for by its name, with what follows it and its query", () => {
    const source = pageSource("local_register", ["entries", "2027", "a b"], "order=name");
    expect(viewIn(source, "es", null)).toBe("/plugins/pages/local_register/entries?path=2027%2Fa+b&query=order%3Dname&language=es");
    expect(source.at).toEqual({ as: "address", value: { path: "2027/a b", query: "order=name" } });
    expect(pageSource("local_register", [], "").view).toBe("/plugins/pages/local_register/index?path=&query=");
  });
});

describe("the widget of a plugin", () => {
  it("is asked for by its place, and its settings are never sent", async () => {
    api.serverApi.mockResolvedValue({ plugin: "Board", view: { version: 1, title: "Notes" }, images: {} });
    expect(drawnWith(await installedWidget(placement, page, size))).toBe(LazyPluginView);
    expect(api.serverApi).toHaveBeenCalledWith("/plugins/widgets/widget_board/view?page=courses.course&scope=s&x=4&y=1&language=es&time_zone=Europe%2FMadrid");
  });

  it("leaves no room with nothing to show, and is told by its name where it is not placed yet", async () => {
    api.serverApi.mockResolvedValue({ plugin: "Board", view: { version: 1, body: [] }, images: {} });
    expect(await installedWidget(placement, page, size)).toBeNull();
    api.serverApi.mockRejectedValue(new ApiError(404, "not_found"));
    expect(drawnWith(await installedWidget(placement, page, size))).toBe(WidgetStandIn);
    expect(drawnWith(await installedWidget(placement, undefined, size))).toBe(WidgetStandIn);
    api.serverApi.mockRejectedValue(new ApiError(503, "plugins.plugin_failed"));
    await expect(installedWidget(placement, page, size)).rejects.toThrow("plugins.plugin_failed");
  });

  it("does not keep the page waiting when it is slow", async () => {
    vi.useFakeTimers();
    api.serverApi.mockReturnValue(new Promise(() => undefined));
    const drawn = renderWidgets([placement], { campus: "c", page }, "es", 72, {});
    await vi.advanceTimersByTimeAsync(1000);
    expect(isValidElement((await drawn)[0]!.node)).toBe(true);
    vi.useRealTimers();
  });
});

describe("the texts of a plugin", () => {
  it("add to those of the client and never take their place", () => {
    const t = translatorOf("en", { "action.save": "Save" }, {}, { "action.save": "Pay", "widget_board.name": "Board" });
    expect([t("action.save"), t("widget_board.name")]).toEqual(["Save", "Board"]);
  });
});
