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

/** The second factors of somebody else: seen by whoever reads accounts, taken away only after asking. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { ApiError } from "../../src/api/problem";
import type { SecondFactor } from "../../src/api/types";
import { FactorsOf } from "../../src/features/admin/people/FactorsOf";
import "./support/render";

const router = vi.hoisted(() => ({ refresh: vi.fn() }));
const api = vi.hoisted(() => vi.fn());

vi.mock("next/navigation", () => ({ useRouter: () => router }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key, date: (iso: string) => iso, relative: (iso: string) => iso }) }));
vi.mock("../../src/api/browser", () => ({ browserApi: api }));

const PHONE: SecondFactor = { id: "f-1", kind: "totp", label: "Phone", created_at: "2027-01-10T10:00:00Z", last_used_at: null };

const text = () => document.body.textContent ?? "";
const buttons = (name: string) => [...document.querySelectorAll("button")].filter((button) => button.textContent?.includes(name));
const draw = (factors: readonly SecondFactor[], resets: boolean) =>
  act(async () =>
    createRoot(document.body.appendChild(document.createElement("div"))).render(
      <ToastProvider closeLabel="Close">
        <FactorsOf account="lea" name="Lea" factors={factors} resets={resets} />
      </ToastProvider>,
    ),
  );

beforeEach(() => {
  document.body.replaceChildren();
  router.refresh.mockReset();
  api.mockReset();
});

it("only shows them to whoever may not take them away, and offers nothing when there are none", async () => {
  await draw([PHONE], false);
  expect(text()).toContain("Phone");
  expect(buttons("admin.people.factors.reset")).toHaveLength(0);
  document.body.replaceChildren();
  await draw([], true);
  expect(text()).toContain("admin.people.factors.empty");
  expect(buttons("admin.people.factors.reset")).toHaveLength(0);
});

it("takes them away once it is confirmed", async () => {
  await draw([PHONE], true);
  await act(async () => buttons("admin.people.factors.reset")[0]!.click());
  expect(text()).toContain("admin.people.factors.reset.lead");
  expect(api).not.toHaveBeenCalled();
  await act(async () => buttons("admin.people.factors.reset").at(-1)!.click());
  expect(api).toHaveBeenCalledExactlyOnceWith("/identity/accounts/lea/second-factors", { method: "DELETE" });
  expect(router.refresh).toHaveBeenCalledOnce();
});

it("says why it may not be done for somebody who may do more", async () => {
  api.mockRejectedValue(new ApiError(403, "identity.holds_more"));
  await draw([PHONE], true);
  await act(async () => buttons("admin.people.factors.reset")[0]!.click());
  await act(async () => buttons("admin.people.factors.reset").at(-1)!.click());
  expect(text()).toContain("admin.people.factors.more");
  expect(router.refresh).not.toHaveBeenCalled();
});
