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

/** The sign-in with a second factor: every answer of the API leaves the person something to do. */

import { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { ToastProvider } from "@kampus/ui";

import { ApiError } from "../../src/api/problem";
import { SignInForm } from "../../src/features/session/SignInForm";
import "./support/render";

const router = vi.hoisted(() => ({ replace: vi.fn(), refresh: vi.fn() }));
const api = vi.hoisted(() => vi.fn());

vi.mock("next/navigation", () => ({ useRouter: () => router }));
vi.mock("../../src/i18n/I18nProvider", () => ({ useI18n: () => ({ t: (key: string) => key, or: (_: string, other: string) => other }) }));
vi.mock("../../src/api/browser", () => ({ browserApi: api }));
vi.mock("qrcode", () => ({ toDataURL: () => Promise.resolve("data:image/png;base64,") }));

const text = () => document.body.textContent ?? "";
const field = (name: string) => document.querySelector<HTMLInputElement>(`input[name="${name}"]`)!;
/** What the API gives for an authenticator app. */
const setup = { secret: "ABCDEFGH", uri: "otpauth://totp/x?secret=ABCDEFGH" };

/** The page of the sign-in. */
async function open() {
  const root = createRoot(document.body.appendChild(document.createElement("div")));
  await act(async () =>
    root.render(
      <ToastProvider closeLabel="Close">
        <SignInForm options={{ self_sign_up: false, providers: [] }} />
      </ToastProvider>,
    ),
  );
}

/** Fills the fields of the form that shows and sends it. */
async function send(values: Readonly<Record<string, string>>) {
  for (const [name, value] of Object.entries(values)) field(name).value = value;
  await act(async () => document.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
}

const waiting = (methods: readonly string[]) => ({ status: "second_factor_required", challenge: "one-time", methods });
const credentials = { name: "ana.lopez", password: "a long password" };

beforeEach(() => {
  document.body.replaceChildren();
  window.history.replaceState(null, "", "/sign-in");
  for (const mock of [router.replace, router.refresh, api]) mock.mockReset();
});

describe("an account that must have a second factor and has none", () => {
  it("sets up its app, reads its recovery codes and goes in", async () => {
    await open();
    api.mockResolvedValueOnce(waiting([]));
    api.mockResolvedValueOnce(setup);
    await send(credentials);
    expect(api).toHaveBeenLastCalledWith("/identity/auth/second-factor/setup", { method: "POST", body: { challenge: "one-time" } });
    expect(text()).toContain("ABCD EFGH");
    api.mockResolvedValueOnce({ status: "signed_in", recovery_codes: ["first-code", "second-code"] });
    await send({ code: "123 456" });
    expect(api).toHaveBeenLastCalledWith("/identity/auth/second-factor", { method: "POST", body: { challenge: "one-time", proof: { kind: "enrol_totp", label: "factor.method.totp", secret: "ABCDEFGH", code: "123456" } } });
    expect(text()).toContain("second-code");
    expect(router.replace).not.toHaveBeenCalled();
    const saved = [...document.querySelectorAll("button")].find((button) => button.textContent?.includes("codes.done"))!;
    await act(async () => saved.click());
    expect(router.replace).toHaveBeenCalledWith("/");
  });

  it("tries another code of the app after a wrong one, as the sign-in waits for it", async () => {
    await open();
    api.mockResolvedValueOnce(waiting([]));
    api.mockResolvedValueOnce(setup);
    await send(credentials);
    api.mockRejectedValueOnce(new ApiError(422, "identity.totp_code_wrong"));
    await send({ code: "000000" });
    expect(text()).toContain("totp.failed");
    expect(text()).toContain("ABCD EFGH");
  });

  it("sets it up too when it comes back from a provider", async () => {
    window.history.replaceState(null, "", "/sign-in#challenge=one-time&methods=");
    api.mockResolvedValueOnce(setup);
    await open();
    expect(text()).toContain("ABCD EFGH");
  });
});

describe("an account with a second factor", () => {
  it("goes in at once with its code", async () => {
    await open();
    api.mockResolvedValueOnce(waiting(["totp"]));
    await send(credentials);
    api.mockResolvedValueOnce({ status: "signed_in", recovery_codes: null });
    await send({ code: "123456" });
    expect(router.replace).toHaveBeenCalledWith("/");
  });

  it("starts again after a wrong code, which ends the sign-in, with its name written", async () => {
    await open();
    api.mockResolvedValueOnce(waiting(["totp"]));
    await send(credentials);
    api.mockRejectedValueOnce(new ApiError(401, "identity.second_factor_failed"));
    await send({ code: "000000" });
    expect(text()).toContain("factor.again");
    expect(field("name").value).toBe("ana.lopez");
    expect(field("password").value).toBe("");
  });

  it("starts again when the sign-in waited too long", async () => {
    await open();
    api.mockResolvedValueOnce(waiting(["totp"]));
    await send(credentials);
    api.mockRejectedValueOnce(new ApiError(422, "identity.token_invalid"));
    await send({ code: "123456" });
    expect(text()).toContain("factor.expired");
    expect(field("password")).not.toBeNull();
  });

  it("stays when the campus asks to wait, as the sign-in still counts", async () => {
    await open();
    api.mockResolvedValueOnce(waiting(["totp"]));
    await send(credentials);
    api.mockRejectedValueOnce(new ApiError(429, "identity.sign_in_throttled"));
    await send({ code: "123456" });
    expect(text()).toContain("error.throttled");
    expect(field("code")).not.toBeNull();
  });
});
