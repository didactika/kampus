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

/** A name changed where it is read: what saves it, what leaves it and what keeps the field open. */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { RenameInPlace } from "../../src/features/shell/RenameInPlace";
import "./support/render";

let root: Root;
let place: HTMLElement;

beforeEach(() => {
  place = document.body.appendChild(document.createElement("div"));
  root = createRoot(place);
});

afterEach(async () => {
  await act(async () => root.unmount());
  place.remove();
});

const field = () => place.querySelector("input");
const pencil = () => place.querySelector("button")!;

/** Shows the name and opens its field. */
async function open(onRename: (name: string) => Promise<boolean>) {
  await act(async () => root.render(<RenameInPlace name="Unit 1" label="Rename Unit 1" onRename={onRename} />));
  await act(async () => pencil().click());
}

/** Writes a name and presses a key, or leaves the field. */
async function write(name: string, key: "Enter" | "Escape" | "leaves") {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field(), name);
    field()!.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await act(async () => {
    if (key === "leaves") field()!.blur();
    else field()!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
  });
}

describe("a name changed in place", () => {
  it("is saved once with Enter, shows at once and gives the focus back", async () => {
    const save = vi.fn(async () => true);
    await open(save);
    expect(field()!.getAttribute("aria-label")).toBe("Rename Unit 1");
    await write("  Welcome ", "Enter");
    expect(save.mock.calls).toEqual([["Welcome"]]);
    expect(place.textContent).toContain("Welcome");
    expect(document.activeElement).toBe(pencil());
  });

  it("is saved when the field is left", async () => {
    const save = vi.fn(async () => true);
    await open(save);
    await write("Welcome", "leaves");
    expect(save).toHaveBeenCalledExactlyOnceWith("Welcome");
  });

  it.each([["Welcome", "Escape"], ["Unit 1", "Enter"], ["   ", "Enter"]] as const)("stays as it was with %j and %s", async (name, key) => {
    const save = vi.fn(async () => true);
    await open(save);
    await write(name, key);
    expect(save).not.toHaveBeenCalled();
    expect(field()).toBeNull();
    expect(place.textContent).toContain("Unit 1");
  });

  it("keeps what was written when it could not be saved", async () => {
    await open(async () => false);
    await write("Welcome", "Enter");
    expect(field()!.value).toBe("Welcome");
  });
});
