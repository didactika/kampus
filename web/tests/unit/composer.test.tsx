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

/** Where a message is written: what is written is handed over as it changes, whatever its owner answers. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Composer } from "../../src/features/messages/Composer";
import "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key, language: "en" }) }));

afterEach(() => vi.restoreAllMocks());

/** Writes in a field as a person does. */
function write(field: HTMLTextAreaElement, text: string) {
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(field, text);
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

describe("a message being written", () => {
  it("is handed over at each change and shows again when its conversation is opened again", async () => {
    const failed = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const drafts = new Map<string, { readonly text: string; readonly files: readonly unknown[] }>();
    const place = document.body.appendChild(document.createElement("div"));
    const open = async () => {
      const root = createRoot(place);
      const written = drafts.get("a") as never;
      await act(async () => root.render(<Composer scope="campus" written={written} onWrite={(draft) => drafts.set("a", draft)} onSend={async () => true} />));
      return root;
    };
    const first = await open();
    await act(async () => write(place.querySelector("textarea")!, "Half written"));
    await act(async () => first.unmount());
    expect(drafts.get("a")?.text).toBe("Half written");
    await open();
    expect(place.querySelector("textarea")!.value).toBe("Half written");
    expect(failed.mock.calls.filter(([told]) => String(told).includes("effect"))).toEqual([]);
  });
});
