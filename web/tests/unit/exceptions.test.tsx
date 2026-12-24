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

/** The exceptions of an activity: what their fields hold and send, and what the page shows and asks for. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import { BLANK, type Exception, valuesOf, whomOf, writtenOf } from "../../src/features/course/activity/exceptions";
import { ExceptionsView } from "../../src/features/course/activity/ExceptionsView";
import "./support/render";

vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string, params?: Record<string, unknown>) => [key, ...Object.values(params ?? {})].join(" "), language: "en", timeZone: "UTC", date: (at: string) => at }) }));
const run = vi.fn();
vi.mock("../../src/features/shell/useAction", () => ({ useAction: () => ({ busy: false, run, problems: {}, forget: () => undefined }) }));

const GIVEN = { id: "e1", module: "m1", target: { group: "g1" }, opens_at: null, closes_at: null, due_at: "2030-01-20T09:00:00Z", cutoff_at: null, time_limit_seconds: 5400, attempts: 3, reason: "A trip", version: 1 } as unknown as Exception;

afterEach(() => {
  document.body.replaceChildren();
  run.mockReset();
});

describe("the fields of an exception", () => {
  it("hold what it changes and send it back as it was", () => {
    const written = writtenOf(GIVEN, "Europe/Madrid");
    expect(written).toEqual({ ...BLANK, due_at: "2030-01-20T10:00", time_limit_seconds: "90", attempts: "3" });
    expect(valuesOf(written, "Europe/Madrid")).toMatchObject({ opens_at: null, closes_at: null, cutoff_at: null, time_limit_seconds: 5400, attempts: 3 });
    expect(Date.parse(String(valuesOf(written, "Europe/Madrid").due_at))).toBe(Date.parse("2030-01-20T09:00:00Z"));
  });

  it("tell a person from a group", () => {
    expect([whomOf(GIVEN.target), whomOf({ person: "p1" })]).toEqual([{ kind: "group", id: "g1" }, { kind: "person", id: "p1" }]);
  });
});

describe("the page of the exceptions", () => {
  const show = async (exceptions: readonly Exception[]) => {
    const place = document.body.appendChild(document.createElement("div"));
    const root = createRoot(place);
    await act(async () => root.render(<ExceptionsView course="c1" module="m1" limits={["due_at", "attempts"]} exceptions={exceptions} groups={[{ id: "g1", name: "Morning" }]} names={{}} />));
    return place;
  };
  const press = (name: string) => act(async () => [...document.querySelectorAll<HTMLElement>("button, [role=menuitem]")].find((one) => (one.getAttribute("aria-label") ?? one.textContent)?.startsWith(name))!.click());

  it("lists whom each is for, what it changes of what is limited, and why", async () => {
    const place = await show([GIVEN]);
    expect(place.textContent).toContain("Morning");
    expect(place.textContent).toContain("activity.due 2030-01-20T09:00:00Z · activity.attempts 3 · A trip");
    expect(place.textContent).not.toContain("activity.time");
  });

  it("opens the one there is with its values, and asks only for what the activity limits", async () => {
    await show([GIVEN]);
    await press("builder.actions.of Morning");
    await press("exceptions.edit");
    const fields = [...document.querySelectorAll<HTMLInputElement>("[role=dialog] input")].map((field) => field.value);
    expect(fields).toEqual(["2030-01-20T09:00", "3"]);
  });

  it("says there are none", async () => {
    expect((await show([])).textContent).toContain("exceptions.none");
  });
});
