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

/** How many people a report lists, and whether one message reaches them all. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MOST_WRITTEN, PeopleListed } from "../../src/features/reports/PeopleListed";
import "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string, params?: Record<string, unknown>) => [key, ...Object.values(params ?? {})].join(" ") }) }));

const draw = (many: number | null, writes = true) => act(async () => createRoot(document.body.appendChild(document.createElement("div"))).render(<PeopleListed many={many} onWrite={writes ? () => undefined : undefined} />));
const button = () => document.querySelector("button");
/** What the button says of itself besides its name. */
const said = () => document.getElementById(button()!.getAttribute("aria-describedby")!)!.textContent;

afterEach(() => document.body.replaceChildren());

describe("the people a report lists", () => {
  it("are written to when one message reaches them all", async () => {
    await draw(MOST_WRITTEN);
    expect([button()!.disabled, said()]).toEqual([false, "reports.people 500"]);
  });

  it("are said to be too many before anybody writes to them", async () => {
    await draw(MOST_WRITTEN + 1);
    expect([button()!.disabled, said()]).toEqual([true, "reports.people 501. reports.write.most 500"]);
  });

  it("are only counted for whoever may not write", async () => {
    await draw(20000, false);
    expect([button(), document.body.textContent]).toEqual([null, "reports.people 20000"]);
  });
});
