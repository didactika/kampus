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

/**
 * A person whose role asks for a second factor and who has none sets it up while signing in, and signs in with it from
 * then on. The role asks for it only while the test lasts, and nobody but the person made for the test is given it.
 */

import { expect, test } from "@playwright/test";
import crypto from "node:crypto";

import { CHANGE, giveCredentials, MAILBOX, somebody, SOON, takeAway, type Somebody } from "./somebody";
import { expectAccessible, t } from "./support";

/** The code an authenticator app shows now for a key as it is written on the page. */
function codeOf(key: string): string {
  const bits = [...key.replace(/\s/g, "")].map((letter) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".indexOf(letter).toString(2).padStart(5, "0")).join("");
  const secret = Buffer.from((bits.match(/.{8}/g) ?? []).map((byte) => Number.parseInt(byte, 2)));
  const step = Buffer.alloc(8);
  step.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000)));
  const digest = crypto.createHmac("sha1", secret).update(step).digest();
  return String((digest.readUInt32BE(digest.at(-1)! & 0x0f) & 0x7fffffff) % 1_000_000).padStart(6, "0");
}

test("whoever must have a second factor and has none sets it up while signing in, and a wrong code never leaves them without a way in", async ({ page, browser }) => {
  test.skip(!MAILBOX, "the mailbox of the installation is not given");
  test.setTimeout(150_000);
  page.setDefaultTimeout(SOON.timeout);
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string };
  const roles = (await (await page.request.get(`/api/v1/access/scopes/${me.campus}/roles`)).json()) as readonly { readonly id: string; readonly template: string; readonly second_factor_required: boolean }[];
  const role = roles.find((r) => r.template === "course_creator" && !r.second_factor_required);
  const categories = (await (await page.request.get(`/api/v1/courses/campuses/${me.campus}/categories`)).json()) as readonly { readonly scope: string }[];
  test.skip(!role || !categories[0], "the campus has no role to ask for a second factor, or no category to give it in");
  const asks = (required: boolean) => page.request.put(`/api/v1/access/roles/${role!.id}/second-factor`, { headers: CHANGE, data: { required } });
  let ana: Somebody | null = null;
  let grant = "";
  try {
    ana = await somebody(page, browser, me.campus, `Ana-${Date.now().toString(36)}`);
    await expect(ana.page.getByRole("heading", { level: 1 }).first(), "the home greets by the name of the profile, unless the campus wrote its own heading").not.toContainText(ana.email, SOON);
    const given = await page.request.post(`/api/v1/access/scopes/${categories[0]!.scope}/grants`, { headers: CHANGE, data: { role: role!.id, principal: ana.id } });
    expect(given.status(), await given.text()).toBe(201);
    grant = ((await given.json()) as { readonly id: string }).id;
    expect((await asks(true)).ok()).toBe(true);

    const door = ana.page;
    await door.context().clearCookies();
    await door.goto("/sign-in");
    await giveCredentials(door, ana.email, ana.password);
    await expect(door.getByRole("heading", { name: t("factor.setup.title") })).toBeVisible(SOON);
    await expect(door.getByRole("img", { name: t("totp.qr") })).toBeVisible(SOON);
    await expectAccessible(door);
    const key = door.getByText(/^[A-Z2-7]{4}( [A-Z2-7]{4}){7}$/);
    const offered = await key.innerText();

    await door.getByRole("textbox", { name: t("totp.code") }).fill(codeOf(offered) === "000000" ? "111111" : "000000");
    await door.getByRole("button", { name: t("factor.setup.submit") }).click();
    await expect(door.getByText(t("factor.setup.again"))).toBeVisible(SOON);
    await expect(door.getByRole("textbox", { name: t("signin.name") })).toHaveValue(ana.email);
    await giveCredentials(door, ana.email, ana.password);
    await expect(key, "the key already in the app is still the one").toHaveText(offered, SOON);

    await door.getByRole("textbox", { name: t("totp.code") }).fill(codeOf(offered));
    await door.getByRole("button", { name: t("factor.setup.submit") }).click();
    const codes = door.getByRole("dialog", { name: t("codes.title") });
    await expect(codes).toBeVisible(SOON);
    await expectAccessible(door);
    const recovery = await codes.getByRole("listitem").first().innerText();
    await codes.getByRole("button", { name: t("codes.done") }).click();
    await expect(door).toHaveURL(/\/$/, SOON);

    await door.context().clearCookies();
    await door.goto("/sign-in");
    await giveCredentials(door, ana.email, ana.password);
    await door.getByRole("button", { name: t("factor.method.recovery_code") }).click();
    await door.getByRole("textbox", { name: t("factor.method.recovery_code") }).fill(recovery);
    await door.getByRole("button", { name: t("factor.submit") }).click();
    await expect(door).toHaveURL(/\/$/, SOON);
  } finally {
    const restored = await asks(false);
    if (grant) await page.request.delete(`/api/v1/access/grants/${grant}`, { headers: CHANGE });
    if (ana) await takeAway(page, ana.id);
    expect(restored.ok(), "the role asks for what it asked before").toBe(true);
  }
});
