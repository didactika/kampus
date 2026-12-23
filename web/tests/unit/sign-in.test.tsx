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

/** Signing in with an account that must give a second factor: setting one up, and a code that is wrong. */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { SignInForm } from "../../src/features/session/SignInForm";
import "./support/render";

const router = vi.hoisted(() => ({ replace: vi.fn(), refresh: vi.fn() }));

vi.mock("next/navigation", () => ({ useRouter: () => router }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key }) }));

/** What the API answers to each address, and what it was sent. */
const answers = new Map<string, () => Response>();
const sent: { readonly path: string; readonly body: unknown }[] = [];
let place: HTMLElement;
let root: Root;

beforeEach(async () => {
  answers.clear();
  sent.length = 0;
  router.replace.mockClear();
  vi.stubGlobal("fetch", async (address: string, init?: RequestInit) => {
    const path = address.replace("/api/v1", "");
    sent.push({ path, body: init?.body ? JSON.parse(String(init.body)) : null });
    return answers.get(path)?.() ?? Response.json({ code: "not_expected" }, { status: 500 });
  });
  place = document.body.appendChild(document.createElement("div"));
  root = createRoot(place);
  await act(async () =>
    root.render(
      <ToastProvider closeLabel="close">
        <SignInForm options={{ self_sign_up: false, providers: [] }} />
      </ToastProvider>,
    ),
  );
});

afterEach(async () => {
  await act(async () => root.unmount());
  place.remove();
  vi.unstubAllGlobals();
});

/** Fills in the form that shows and sends it. */
async function send(values: Readonly<Record<string, string>>) {
  const form = place.querySelector("form")!;
  for (const [name, value] of Object.entries(values)) {
    const field = form.querySelector<HTMLInputElement>(`input[name="${name}"]`)!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, value);
    await act(async () => field.dispatchEvent(new Event("input", { bubbles: true })));
  }
  await act(async () => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
  await act(async () => new Promise((done) => setTimeout(done, 20)));
}

/** Passes the first step, which asks for a second factor of these kinds. */
async function asked(methods: readonly string[]) {
  answers.set("/identity/auth/sign-in", () => Response.json({ status: "second_factor_required", challenge: "c1", methods }));
  await send({ name: "ada", password: "a-long-sentence" });
}

describe("a sign-in that asks for a second factor", () => {
  it("lets an account without one add an app, keeps the page after a wrong code and shows the recovery codes", async () => {
    answers.set("/identity/auth/second-factor/setup", () => Response.json({ secret: "ABCDEFGH", uri: "otpauth://totp/x?secret=ABCDEFGH" }));
    await asked([]);
    expect(sent.at(-1)).toEqual({ path: "/identity/auth/second-factor/setup", body: { challenge: "c1" } });
    expect(place.textContent).toContain("ABCD EFGH");

    answers.set("/identity/auth/second-factor", () => Response.json({ code: "identity.totp_code_wrong" }, { status: 422 }));
    await send({ code: "000000" });
    expect(place.textContent).toContain("totp.failed");

    answers.set("/identity/auth/second-factor", () => Response.json({ status: "signed_in", recovery_codes: ["one-two"] }));
    await send({ code: "123 456" });
    expect(sent.at(-1)?.body).toEqual({ challenge: "c1", proof: { kind: "enrol_totp", label: "factor.method.totp", secret: "ABCDEFGH", code: "123456" } });
    expect(document.body.textContent).toContain("one-two");
    expect(router.replace).not.toHaveBeenCalled();
    const kept = [...document.querySelectorAll("button")].find((b) => b.textContent?.includes("codes.done"))!;
    await act(async () => kept.click());
    expect(router.replace).toHaveBeenCalledWith("/");
  });

  it("starts again after a wrong code, which ends the sign-in", async () => {
    await asked(["totp"]);
    answers.set("/identity/auth/second-factor", () => Response.json({ code: "identity.second_factor_failed" }, { status: 401 }));
    await send({ code: "000000" });
    expect(place.querySelector('input[name="password"]')).not.toBeNull();
    expect(place.textContent).toContain("factor.again");
  });
});
