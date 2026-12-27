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

/** The dialog that names a group or a set: what it sends, and that it keeps what it does not show. */

import { act } from "react";
import { afterEach, expect, it, vi } from "vitest";

import { GroupDialog, type Named } from "../../src/features/course/participants/GroupDialog";
import { rootIn } from "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key }) }));
vi.mock("../../src/features/shell/useAction", () => ({ useAction: () => ({ busy: false, run: (change: () => Promise<unknown>) => change(), problems: {}, forget: () => undefined }) }));
const sent = vi.hoisted(() => vi.fn(async () => undefined));
vi.mock("../../src/api/browser", async (real) => ({ ...(await real<object>()), browserApi: sent }));

const GROUP = { id: "g1", course: "c1", section: "s1", name: "Morning", code: "M", description: "The first shift", visibility: "members", version: 4, members: [] } as const;

afterEach(() => sent.mockClear());

/** Opens the dialog, sends it as it is and answers whether it closed. */
async function sendAs(named: Named) {
  const close = vi.fn();
  await act(async () => rootIn(document.body.appendChild(document.createElement("div"))).render(<GroupDialog course="c1" named={named} onClose={close} />));
  await act(async () => document.querySelector<HTMLButtonElement>("[role=dialog] button[type=submit]")!.click());
  return close.mock.calls.length === 1;
}

it("changes a group only as it was read, with the section and the code it had", async () => {
  expect(await sendAs({ kind: "group", one: GROUP })).toBe(true);
  expect(sent).toHaveBeenCalledWith("/courses/groups/g1", {
    method: "PUT",
    headers: { "If-Match": '"4"' },
    body: { name: "Morning", code: "M", description: "The first shift", section: "s1", visibility: "members" },
  });
});

it("changes a set by its name alone", async () => {
  await sendAs({ kind: "set", one: { id: "s1", name: "Shifts", code: "S", groups: [] } });
  expect(sent).toHaveBeenCalledWith("/courses/group-sets/s1", { method: "PUT", headers: {}, body: { name: "Shifts", code: "S" } });
});

it("does not send a group without a name", async () => {
  expect(await sendAs({ kind: "group" })).toBe(false);
  expect(sent).not.toHaveBeenCalled();
});
