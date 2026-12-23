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

/** A widget that failed on the page: it says so, and it is drawn again when the person tries again. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, vi } from "vitest";

import { WidgetBoundary } from "../../src/features/layouts/WidgetBoundary";
import "./support/render";

const refresh = vi.hoisted(() => vi.fn());
vi.mock("next/navigation", () => ({ useRouter: () => ({ refresh }), unstable_rethrow: () => undefined }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key }) }));

describe("a widget that failed on the page", () => {
  it("comes back when it is tried again and no longer fails", async () => {
    const said = vi.spyOn(console, "error").mockImplementation(() => undefined);
    let failing = true;
    function Widget() {
      if (failing) throw new Error("no answer");
      return <p>fine</p>;
    }
    const place = document.body.appendChild(document.createElement("div"));
    await act(async () => createRoot(place).render(<WidgetBoundary><Widget /></WidgetBoundary>));
    expect(place.textContent).toContain("widget.failed");
    failing = false;
    await act(async () => place.querySelector("button")!.click());
    expect(refresh).toHaveBeenCalledOnce();
    expect(place.textContent).toBe("fine");
    said.mockRestore();
  });
});
