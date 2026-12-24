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

/** A dialog whose code comes when it opens: nothing before, and the same dialog from then on. */

import { act, type ComponentType } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";

import { whenOpened } from "../../src/features/shell/when-opened";
import "./support/render";

/** A dialog that says whether it is open. */
const Said: ComponentType<{ readonly open: boolean }> = ({ open }) => <p>{open ? "open" : "closed"}</p>;

it("is asked for once, the first time it opens, and stays to close", async () => {
  const load = vi.fn(async () => Said);
  const Later = whenOpened(load);
  const place = document.body.appendChild(document.createElement("div"));
  const root = createRoot(place);
  const show = (open: boolean) => act(async () => root.render(<Later open={open} />));
  await show(false);
  expect(load).not.toHaveBeenCalled();
  expect(place.textContent).toBe("");
  await show(true);
  expect(place.textContent).toBe("open");
  await show(false);
  expect(place.textContent).toBe("closed");
  await show(true);
  expect(load).toHaveBeenCalledOnce();
  await act(async () => root.unmount());
  place.remove();
});
