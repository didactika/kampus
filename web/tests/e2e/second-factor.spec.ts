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
 * then on. Once they lose it, the campus takes it away and they set another up. The role asks for it only while the test
 * lasts, and nobody but the person made for the test is given it.
 */

import { expect } from "@playwright/test";
import crypto from "node:crypto";

import { test } from "./fixtures";
import { enter } from "./people";
import { account, change, expectAccessible, read, self, SOON, t, tAccount } from "./support";

/** The code an authenticator app shows now for a key as it is written on the page. */
function codeOf(key: string): string {
  const bits = [...key.replace(/\s/g, "")].map((letter) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".indexOf(letter).toString(2).padStart(5, "0")).join("");
  const secret = Buffer.from((bits.match(/.{8}/g) ?? []).map((byte) => Number.parseInt(byte, 2)));
  const step = Buffer.alloc(8);
  step.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000)));
  const digest = crypto.createHmac("sha1", secret).update(step).digest();
  return String((digest.readUInt32BE(digest.at(-1)! & 0x0f) & 0x7fffffff) % 1_000_000).padStart(6, "0");
}

test("whoever must have a second factor and has none sets it up while signing in, a wrong code never leaves them without a way in, and the campus takes a lost one away", async ({ page, undo, person }) => {
  test.setTimeout(150_000);
  page.setDefaultTimeout(SOON.timeout);
  const { campus } = await self(page);
  const roles = await read<readonly { readonly id: string; readonly template: string; readonly second_factor_required: boolean }[]>(page, `/access/scopes/${campus}/roles`);
  const role = roles.find((r) => r.template === "course_creator" && !r.second_factor_required);
  const [category] = await read<readonly { readonly scope: string }[]>(page, `/courses/campuses/${campus}/categories`);
  test.skip(!role || !category, "the campus has no role to ask for a second factor, or no category to give it in");
  const asks = async (required: boolean) => {
    const { version } = await read<{ readonly version: number }>(page, `/access/roles/${role!.id}`);
    await change(page, "PUT", `/access/roles/${role!.id}/second-factor`, { required }, { "If-Match": `"${version}"` });
  };

  const ana = await person("Ana");
  const door = ana.page;
  await expect(door.getByRole("heading", { level: 1 }).first(), "the home greets by the name of the profile, unless the campus wrote its own heading").not.toContainText(ana.email, SOON);
  const { id: grant } = await change<{ readonly id: string }>(page, "POST", `/access/scopes/${category!.scope}/grants`, { role: role!.id, principal: ana.id });
  undo(() => change(page, "DELETE", `/access/grants/${grant}`));
  undo(() => asks(false));
  await asks(true);

  await door.context().clearCookies();
  await enter(door, ana.email, ana.password);
  await expect(door.getByRole("heading", { name: t("factor.setup.title") })).toBeVisible(SOON);
  await expect(door.getByRole("img", { name: t("totp.qr") })).toBeVisible(SOON);
  await expectAccessible(door);
  const key = door.getByText(/^[A-Z2-7]{4}( [A-Z2-7]{4}){7}$/);
  const offered = await key.innerText();

  await door.getByRole("textbox", { name: t("totp.code") }).fill(codeOf(offered) === "000000" ? "111111" : "000000");
  await door.getByRole("button", { name: t("factor.setup.submit") }).click();
  await expect(door.getByText(t("totp.failed"))).toBeVisible(SOON);
  await expect(key, "the key already in the app is still the one").toHaveText(offered);

  await door.getByRole("textbox", { name: t("totp.code") }).fill(codeOf(offered));
  await door.getByRole("button", { name: t("factor.setup.submit") }).click();
  const codes = door.getByRole("dialog", { name: t("codes.title") });
  await expect(codes).toBeVisible(SOON);
  await expectAccessible(door);
  const recovery = await codes.getByRole("listitem").first().innerText();
  await codes.getByRole("button", { name: t("codes.done") }).click();
  await expect(door).toHaveURL(/\/$/, SOON);

  await door.context().clearCookies();
  await enter(door, ana.email, ana.password);
  await door.getByRole("button", { name: t("factor.method.recovery_code") }).click();
  await door.getByRole("textbox", { name: t("factor.method.recovery_code") }).fill(recovery);
  await door.getByRole("button", { name: t("factor.submit") }).click();
  await expect(door).toHaveURL(/\/$/, SOON);

  await page.goto(`/admin/people/${ana.id}?tab=sessions`);
  await page.getByRole("button", { name: tAccount("admin.people.factors.reset"), exact: true }).click();
  const asking = page.getByRole("dialog", { name: tAccount("admin.people.factors.reset.title", { name: ana.name }) });
  await expectAccessible(page);
  await asking.getByRole("button", { name: tAccount("admin.people.factors.reset"), exact: true }).click();
  const done = page.getByText(tAccount("admin.people.factors.reset.done"));
  const proof = page.getByRole("dialog", { name: tAccount("stepup.title") });
  await expect(done.or(proof)).toBeVisible(SOON);
  if (await proof.isVisible()) {
    await proof.getByLabel(tAccount("signin.password")).first().fill(account().password);
    await proof.getByRole("button", { name: tAccount("stepup.submit") }).click();
  }
  await expect(done).toBeVisible(SOON);
  await expect(page.getByText(tAccount("admin.people.factors.empty"))).toBeVisible(SOON);

  await door.goto("/account");
  await expect(door, "their sessions ended").toHaveURL(/\/sign-in/, SOON);
  await enter(door, ana.email, ana.password);
  await expect(door.getByRole("heading", { name: t("factor.setup.title") }), "they set another one up").toBeVisible(SOON);
});
