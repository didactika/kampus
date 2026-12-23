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
 * What a person changes of their own account: the profile and its picture, the language, the notifications, the second
 * factor and a password they forgot. Each test has a person of its own, who goes with it.
 */

import { expect, type Page } from "@playwright/test";
import crypto from "node:crypto";

import { translator } from "../../src/i18n/bundles";
import { test } from "./fixtures";
import { enter, freshPage, MAILBOX, newPassword, signIn, tokenFor } from "./people";
import { expectAccessible, read, self, SOON, t } from "./support";

/** The code an authenticator app shows now for a secret, some steps of thirty seconds later when asked. */
function codeOf(secret: string, later = 0): string {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
  const bits = [...secret.replace(/[\s=]/g, "")].map((letter) => alphabet.indexOf(letter).toString(2).padStart(5, "0")).join("");
  const key = Buffer.from(bits.match(/.{8}/g)!.map((byte) => parseInt(byte, 2)));
  const step = Buffer.alloc(8);
  step.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000) + later));
  const digest = crypto.createHmac("sha1", key).update(step).digest();
  const at = digest[digest.length - 1]! & 0xf;
  return String((digest.readUInt32BE(at) & 0x7fffffff) % 1_000_000).padStart(6, "0");
}

/** Proves it is them when the page asks before a delicate change. */
async function prove(page: Page, password: string): Promise<void> {
  const asking = page.getByRole("dialog", { name: t("stepup.title") });
  await page.addLocatorHandler(asking, async () => {
    await asking.getByLabel(t("signin.password")).first().fill(password);
    await asking.getByRole("button", { name: t("stepup.submit") }).click();
  });
}

test("a person writes their name and time zone, and finds them the next time", async ({ person }) => {
  const { page } = await person("Marta");
  await page.goto("/account");
  await page.getByRole("textbox", { name: t("profile.given") }).fill("Marta");
  await page.getByRole("textbox", { name: t("profile.family") }).fill("Example");
  await page.getByRole("button", { name: t("profile.save") }).click();
  await expect(page.getByText(t("profile.saved"))).toBeVisible(SOON);
  await page.reload();
  await expect(page.getByRole("textbox", { name: t("profile.family") })).toHaveValue("Example");
  const profile = await read<{ readonly given_name: string; readonly family_name: string }>(page, "/users/me/profile");
  expect([profile.given_name, profile.family_name]).toEqual(["Marta", "Example"]);
});

test("a picture is chosen, framed and used in the profile, and taken away again", async ({ person }) => {
  const { page, id } = await person("Marta");
  const pictured = async () => (await page.request.get(`/api/v1/users/accounts/${id}/picture`)).ok();
  // The smallest image a browser draws: one pixel.
  const pixel = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
  await page.goto("/account");
  await expect(page.getByRole("heading", { name: t("files.picture.title") })).toBeVisible();
  await page.locator('input[type="file"][accept^="image/png"]').setInputFiles({ name: "me.png", mimeType: "image/png", buffer: pixel });
  const dialog = page.getByRole("dialog", { name: t("files.picture.frame") });
  await dialog.getByRole("img", { name: t("files.picture.window") }).press("ArrowLeft");
  await dialog.getByRole("button", { name: t("files.picture.use") }).click();
  await expect(dialog).toBeHidden(SOON);
  await expect.poll(pictured, SOON).toBe(true);
  await expect(page.getByRole("img", { name: t("files.picture.yours") })).toBeVisible(SOON);
  await page.getByRole("button", { name: t("files.picture.remove") }).click();
  await expect.poll(pictured, SOON).toBe(false);
});

test("the language chosen in the menu of the account is the one of every page, and of the next sign-in", async ({ person, browser }) => {
  const { page, email, password } = await person("Marta");
  const spanish = translator("es");
  const { installed } = await read<{ readonly installed: readonly string[] }>(page, "/customise/languages");
  test.skip(!installed.includes("es"), "the campus speaks one language");
  await page.goto("/courses");
  await page.getByRole("button", { name: t("nav.account") }).click();
  await page.getByRole("menuitem", { name: new RegExp(t("nav.language.title")) }).click();
  await page.getByRole("menuitem", { name: "Spanish", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1, name: spanish("catalogue.title") })).toBeVisible(SOON);
  await expect(page.locator("html")).toHaveAttribute("lang", "es");
  const another = await freshPage(browser);
  await signIn(another, email, password);
  await another.goto("/courses");
  await expect(another.getByRole("heading", { level: 1, name: spanish("catalogue.title") })).toBeVisible(SOON);
  await another.context().close();
});

test("a person chooses how they are told of something, and the choice is kept", async ({ person }) => {
  const { page } = await person("Marta");
  await page.goto("/notifications/preferences");
  const choice = page.getByRole("main").getByRole("switch", { disabled: false }).first();
  const label = (await choice.getAttribute("aria-label"))!;
  const before = await choice.isChecked();
  await choice.click();
  await expect(page.getByText(t("prefs.saved"))).toBeVisible(SOON);
  await page.reload();
  await expect(page.getByRole("switch", { name: label, exact: true })).toBeChecked({ checked: !before });
});

test("an authenticator app is added with its recovery codes, asked for at the next sign-in, and taken away", async ({ person, browser }) => {
  test.setTimeout(90_000);
  const { page, email, password } = await person("Marta");
  await prove(page, password);
  await page.goto("/account?tab=security");
  await page.getByRole("button", { name: t("factors.add.totp") }).click();
  const adding = page.getByRole("dialog", { name: t("factors.add.totp") });
  await expect(adding.getByRole("img", { name: t("totp.qr") })).toBeVisible(SOON);
  const secret = (await adding.getByText(/^([A-Z2-7]{1,4} ?)+$/).textContent())!;
  await adding.getByRole("textbox", { name: t("totp.code") }).fill("000000");
  await adding.getByRole("button", { name: t("totp.confirm") }).click();
  await expect(adding.getByText(t("totp.failed"))).toBeVisible(SOON);
  await adding.getByRole("textbox", { name: t("totp.code") }).fill(codeOf(secret));
  await adding.getByRole("button", { name: t("totp.confirm") }).click();
  const shown = page.getByRole("dialog", { name: t("codes.title") });
  await expect(shown.getByRole("listitem").first()).toBeVisible(SOON);
  const codes = await shown.getByRole("listitem").allTextContents();
  await expectAccessible(page);
  await shown.getByRole("button", { name: t("codes.done") }).click();

  const another = await freshPage(browser);
  await enter(another, email, password);
  await expect(another.getByRole("heading", { name: t("factor.title") })).toBeVisible(SOON);
  await expectAccessible(another);
  // The code of the next half minute: the one of now was used to add the app, and none is taken twice.
  await another.getByRole("textbox", { name: t("factor.code") }).fill(codeOf(secret, 1));
  await another.getByRole("button", { name: t("factor.submit") }).click();
  await expect(another).toHaveURL(/\/$/, SOON);
  await another.context().close();

  // Without the app, a recovery code opens the account, once.
  const third = await freshPage(browser);
  await enter(third, email, password);
  await third.getByRole("button", { name: t("factor.method.recovery_code") }).click();
  await third.getByRole("textbox", { name: t("factor.method.recovery_code") }).fill(codes[0]!);
  await third.getByRole("button", { name: t("factor.submit") }).click();
  await expect(third).toHaveURL(/\/$/, SOON);
  await third.context().close();

  await page.reload();
  await page.getByRole("button", { name: t("factors.remove") }).click();
  await page.getByRole("dialog", { name: t("factors.remove.title") }).getByRole("button", { name: t("factors.remove") }).click();
  await expect(page.getByText(t("factors.empty"))).toBeVisible(SOON);
});

test("a person who forgot their password chooses another from the email, and the old one no longer opens", async ({ page: admin, person, browser }) => {
  test.skip(!MAILBOX, "the mailbox of the installation is not given");
  test.setTimeout(90_000);
  const { email, password } = await person("Marta");
  const page = await freshPage(browser);
  await page.goto("/recovery");
  await page.getByRole("textbox", { name: t("recovery.email") }).fill(email);
  await page.getByRole("button", { name: t("recovery.submit") }).click();
  await expect(page.getByText(t("recovery.sent"))).toBeVisible(SOON);
  const link = `/recovery/complete#token=${await tokenFor(admin.request, email)}`;
  await page.goto(link);
  const next = newPassword();
  await page.getByRole("textbox", { name: t("password.new"), exact: true }).fill(next);
  await page.getByRole("textbox", { name: t("password.confirm"), exact: true }).fill(next);
  await page.getByRole("button", { name: t("password.store") }).click();
  await expect(page.getByText(t("recovery.done"))).toBeVisible(SOON);
  await enter(page, email, password);
  await expect(page.getByText(t("signin.failed"))).toBeVisible(SOON);
  await signIn(page, email, next);
  expect((await self(page)).id).toBeTruthy();
  await page.context().close();

  // The link was for once.
  const late = await freshPage(browser);
  await late.goto(link);
  await expect(late.getByText(t("link.invalid"))).toBeVisible(SOON);
  await late.context().close();
});
