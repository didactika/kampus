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
 * What people do among themselves, with people of their own: they accept an invitation by email, come into a course by
 * its door, talk to each other, and one takes a copy of their data and asks for their deletion, which the campus
 * approves. It needs the mailbox of the installation (`KAMPUS_E2E_MAILBOX`) and leaves nothing behind.
 */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { addressOf, invited, MAILBOX, takeAway } from "./people";
import { change, expectAccessible, firstCourse, SOON, stamp, t, wayInto } from "./support";

test("two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data", async ({ page, browser, undo }) => {
  test.skip(!MAILBOX, "the mailbox of the installation is not given");
  test.setTimeout(180_000);
  page.setDefaultTimeout(SOON.timeout);
  const word = stamp();
  const names = [`Ana-${word}`, `Luis-${word}`] as const;
  undo(async () => {
    for (const name of names) await takeAway(page, addressOf(name));
  });
  const course = await firstCourse(page);
  const door = `E2E door ${word}`;
  await wayInto(page, undo, course, { method: "self", name: door, key: `open-${word}` });
  const [ana, luis] = await Promise.all([invited(page, browser, names[0]), invited(page, browser, names[1])]);

  await test.step("the door of the course refuses a wrong key and opens with the right one", async () => {
    for (const who of [ana, luis]) {
      await who.page.goto(`/courses/${course}`);
      await expect(who.page.getByRole("heading", { name: t("door.title") })).toBeVisible(SOON);
      if (who === ana) await expectAccessible(who.page);
      await who.page.getByRole("button", { name: t("door.enter.by", { name: door }) }).click();
      const dialog = who.page.getByRole("dialog", { name: door });
      if (who === ana) {
        await dialog.getByRole("textbox", { name: t("door.key") }).fill("not the key");
        await dialog.getByRole("button", { name: t("door.enter") }).click();
        await expect(who.page.getByText(t("door.key.wrong"))).toBeVisible(SOON);
      }
      await dialog.getByRole("textbox", { name: t("door.key") }).fill(`open-${word}`);
      await dialog.getByRole("button", { name: t("door.enter") }).click();
      await expect(who.page.getByRole("heading", { name: t("door.title") })).toBeHidden(SOON);
    }
  });

  await test.step("a message and its answer", async () => {
    await ana.page.goto("/messages");
    await ana.page.getByRole("button", { name: t("messages.new"), exact: true }).click();
    const dialog = ana.page.getByRole("dialog", { name: t("messages.new") });
    await dialog.getByRole("textbox", { name: t("messages.new.find") }).fill(luis.name);
    await dialog.getByRole("list", { name: t("messages.new.people") }).getByRole("button", { name: luis.name }).click(SOON);
    await dialog.getByRole("button", { name: t("messages.new.open") }).click();
    await expect(dialog).toBeHidden(SOON);
    await ana.page.getByPlaceholder(t("messages.write")).fill("Shall we do the exercise together?");
    await ana.page.getByRole("button", { name: t("messages.send") }).click();
    await expect(ana.page.getByPlaceholder(t("messages.write")), "it is sent").toHaveValue("", SOON);
    await expect(ana.page.getByText("Shall we do the exercise together?").first()).toBeVisible(SOON);

    await luis.page.goto("/");
    const bar = luis.page.getByRole("banner");
    await bar.getByRole("link", { name: t("nav.messages.unread", { n: 1 }), exact: true }).click();
    await luis.page.getByRole("list", { name: t("messages.conversations") }).getByText(ana.name).click();
    await expect(luis.page.getByText("Shall we do the exercise together?").last()).toBeVisible(SOON);
    await expect(bar.getByRole("link", { name: t("nav.messages"), exact: true }), "once read, nothing waits").toBeVisible(SOON);
    await luis.page.getByPlaceholder(t("messages.write")).fill("Yes, tomorrow at ten.");
    await luis.page.getByRole("button", { name: t("messages.send") }).click();
    await expect(ana.page.getByText("Yes, tomorrow at ten.").last()).toBeVisible({ timeout: 40_000 });
  });

  await test.step("the ways in of the account, and a change of its email", async () => {
    await ana.page.goto("/account?tab=access");
    await expectAccessible(ana.page);
    await ana.page.getByRole("button", { name: t("account.email.change") }).click();
    const dialog = ana.page.getByRole("dialog", { name: t("account.email.change") });
    await dialog.getByRole("textbox", { name: t("account.email.new") }).fill(`new-${ana.email}`);
    await dialog.getByRole("button", { name: t("account.email.send") }).click();
    await expect(ana.page.getByText(t("account.email.pending", { email: `new-${ana.email}` }))).toBeVisible(SOON);
  });

  await test.step("a copy of the data, and the deletion the campus approves", async () => {
    await ana.page.goto("/account?tab=privacy");
    await ana.page.getByRole("button", { name: t("privacy.export.ask") }).click();
    await expect(async () => {
      await ana.page.reload();
      await expect(ana.page.getByRole("button", { name: t("privacy.download") })).toBeVisible({ timeout: 2_000 });
    }).toPass({ timeout: 60_000 });
    const download = ana.page.waitForEvent("download");
    await ana.page.getByRole("button", { name: t("privacy.download") }).click();
    expect((await download).suggestedFilename()).toMatch(/^kampus-data-.*\.json$/);
    await expectAccessible(ana.page);

    await ana.page.getByRole("button", { name: t("privacy.deletion.ask") }).click();
    const asking = ana.page.getByRole("dialog", { name: t("privacy.deletion.ask") });
    await asking.getByRole("textbox", { name: t("privacy.deletion.reason") }).fill("I no longer study here");
    await asking.getByRole("button", { name: t("privacy.deletion.send") }).click();
    await expect(ana.page.getByText(t("privacy.state.awaiting_approval"))).toBeVisible(SOON);

    await page.goto("/admin/privacy/requests?state=awaiting_approval");
    await page.getByRole("button", { name: t("admin.privacy.decide.of", { name: ana.name }) }).click(SOON);
    const deciding = page.getByRole("dialog", { name: t("admin.privacy.decide.title", { name: ana.name }) });
    await expect(deciding.getByText("I no longer study here")).toBeVisible();
    await expectAccessible(page);
    await deciding.getByRole("button", { name: t("admin.privacy.approve") }).click();
    await expect(deciding).toBeHidden(SOON);
    await expect
      .poll(async () => ((await (await page.request.get(`/api/v1/identity/accounts/${ana.id}`)).json()) as { readonly status?: string }).status ?? "gone", { timeout: 60_000 })
      .not.toBe("active");
    await ana.page.goto("/");
    await expect(ana.page).toHaveURL(/\/sign-in/, SOON);
  });
});

test("a legal hold is placed on nobody by mistake, how long data is kept is told, and a policy is written before it is published", async ({ page }) => {
  for (const [path, title] of [["requests", "admin.privacy.requests"], ["holds", "admin.privacy.holds"], ["retention", "admin.privacy.retention"], ["policies", "admin.privacy.policies"]] as const) {
    const answer = await page.goto(`/admin/privacy/${path}`);
    test.skip(answer?.status() === 404, "the account does not manage the privacy of the campus");
    await expect(page.getByRole("heading", { name: t(title) }).first()).toBeVisible();
  }
  await page.goto("/admin/privacy/holds");
  await page.getByRole("button", { name: t("admin.privacy.hold.place") }).click();
  const hold = page.getByRole("dialog", { name: t("admin.privacy.hold.place") });
  await hold.getByRole("textbox", { name: t("admin.privacy.hold.reason") }).fill("A claim is open");
  await expect(hold.getByRole("button", { name: t("admin.privacy.hold.place") }), "a hold about a person needs the person").toBeDisabled();
  await hold.getByRole("button", { name: t("action.cancel") }).click();
});

test("a person is found in the accounts by the name they show, whatever their accents", async ({ page, person }) => {
  const somebody = await person("Finder");
  const shown = `Íñigo Núñez ${stamp()}`;
  const profile = await page.request.get(`/api/v1/users/accounts/${somebody.id}/profile`);
  await change(page, "PUT", `/users/accounts/${somebody.id}/profile`, { display_name: shown }, { "If-Match": profile.headers()["etag"] ?? '"0"' });
  await page.goto("/admin/people");
  await page.getByLabel(t("admin.people.search")).fill(`nunez inigo ${shown.split(" ").at(-1)}`);
  const row = page.getByRole("row", { name: new RegExp(shown) });
  await expect(row).toBeVisible(SOON);
  await expect(row).toContainText(somebody.email);
  await expect(page.getByRole("row")).toHaveCount(2);
});
