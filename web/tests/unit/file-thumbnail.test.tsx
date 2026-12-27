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

/** The thumbnail of a file: asked for only when the API makes one of its type. */

import { act } from "react";
import { afterEach, expect, it, vi } from "vitest";

import { FileThumbnail } from "../../src/features/files/FileThumbnail";
import { rootIn } from "./support/render";

const asked = vi.hoisted(() => vi.fn(async () => ({ state: "ready", url: "/a-small-one.png" })));
vi.mock("../../src/api/browser", () => ({ browserApi: asked }));

afterEach(() => asked.mockClear());

/** Draws the thumbnail of a file of a type, and answers whether it shows a picture. */
async function pictured(type: string) {
  const place = document.body.appendChild(document.createElement("div"));
  await act(async () => rootIn(place).render(<FileThumbnail file="f1" type={type} name="One" />));
  return place.querySelector("img") !== null;
}

it("is the picture the API made of an image", async () => {
  expect(await pictured("image/png")).toBe(true);
  expect(asked).toHaveBeenCalledWith("/files/files/f1/conversions/thumbnail");
});

it("is an icon for what has none, without asking", async () => {
  expect(await pictured("application/pdf")).toBe(false);
  expect(asked).not.toHaveBeenCalled();
});
