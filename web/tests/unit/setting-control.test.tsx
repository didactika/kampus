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

/** The field of a setting: a long text of an activity has room for several lines, and one of a scope stays on one. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, vi } from "vitest";

import { SettingControl } from "../../src/features/admin/settings/SettingControl";
import "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key, language: "en" }) }));

/** Draws the field of a text of at most some characters, and answers its element. */
async function field(max: number, lines: boolean): Promise<string | undefined> {
  const place = document.body.appendChild(document.createElement("div"));
  await act(async () =>
    createRoot(place).render(
      <SettingControl setting={{ key: "activity_poll.options", kind: { type: "text", max }, summary: "Options" }} value="" onChange={() => undefined} disabled={false} labelledBy="name" describedBy="hint" invalid={false} installed={{}} lines={lines} />,
    ),
  );
  return place.querySelector('[aria-labelledby="name"]')?.tagName;
}

describe("the field of a text", () => {
  it("has several lines when the text is long and may have them", async () => {
    expect(await field(5000, true)).toBe("TEXTAREA");
    expect(await field(100, true)).toBe("INPUT");
    expect(await field(2000, false)).toBe("INPUT");
  });
});
