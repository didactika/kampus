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

/** A choice: answered by those of the course, and seen and settled by whoever runs it. */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { created, takeAway } from "./people";
import { furnished } from "./section";
import { change, enrol, expectAccessible, stamp, t, tAccount, wayInto } from "./support";

/** The options of a choice, each with its places. */
const options = (...texts: readonly (readonly [string, number])[]) => texts.map(([text, places]) => ({ id: crypto.randomUUID(), text, places }));

test("a learner answers, changes the answer and sees who chose what, and a place is given once", async ({ page, browser, undo }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const [lea, max] = await Promise.all(["Lea", "Max"].map((who) => created(page, browser, `${who}${stamp()}`)));
  undo(() => takeAway(page, lea!.email));
  undo(() => takeAway(page, max!.email));
  await enrol(page, await wayInto(page, undo, course, { name }), [lea!.id, max!.id]);
  const module = await add("activity_choice", `Workshop ${name}`, { about: "<p>Which one do you prefer?</p>", options: options(["Pottery", 1], ["Weaving", 0]), named: true });

  const learner = lea!.page;
  await learner.goto(address(module));
  const pottery = learner.getByRole("radio", { name: "Pottery" });
  await expect(learner.getByText(t("activity_choice.left", { n: 1, total: 1 }))).toBeVisible();
  await expect(learner.getByText(t("activity_choice.names"))).toBeVisible();
  await expect(learner.getByRole("button", { name: t("activity_choice.send") })).toBeDisabled();
  await pottery.check();
  await learner.getByRole("button", { name: t("activity_choice.send") }).click();
  await expect(learner.getByText(t("activity_choice.mine"), { exact: true })).toBeVisible();
  await expect(learner.getByText(t("activity_choice.people", { n: 1 }))).toBeVisible();
  await expectAccessible(learner);

  await max!.page.goto(address(module));
  await expect(max!.page.getByRole("radio", { name: "Pottery" }), "its only place is taken").toBeDisabled();
  await max!.page.getByText("Weaving", { exact: true }).click();
  await max!.page.getByRole("button", { name: t("activity_choice.send") }).click();
  await expect(max!.page.getByText(t("activity_choice.mine"), { exact: true })).toBeVisible();

  await learner.getByRole("radio", { name: "Weaving" }).check();
  await learner.getByRole("button", { name: t("activity_choice.change"), exact: true }).click();
  await expect(learner.getByText(t("activity_choice.people", { n: 2 }))).toBeVisible();
  await learner.getByRole("button", { name: t("activity_choice.who.of", { name: "Weaving" }) }).click();
  const dialog = learner.getByRole("dialog", { name: "Weaving" });
  await expect(dialog.getByText(max!.name)).toBeVisible();
  await expectAccessible(learner);
  await dialog.getByRole("button", { name: t("activity_choice.close") }).click();
  await learner.getByRole("button", { name: t("activity_choice.withdraw") }).click();
  await expect(learner.getByRole("button", { name: t("activity_choice.send") })).toBeVisible();
  await expect(learner.getByRole("link", { name: t("activity_choice.answers"), exact: true }), "the list is of whoever runs the course").toHaveCount(0);
});

test("a teacher sees who is missing, answers for them and takes the list away", async ({ page, browser, undo }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const lea = await created(page, browser, `Lea${stamp()}`);
  undo(() => takeAway(page, lea.email));
  await enrol(page, await wayInto(page, undo, course, { name }), [lea.id]);
  const [monday, friday] = options(["Monday", 0], ["Friday", 0]);
  const module = await add("activity_choice", `Day ${name}`, { options: [monday, friday] });
  await page.goto(address(module));
  await page.getByRole("link", { name: tAccount("activity_choice.answers"), exact: true }).click();
  await page.getByRole("searchbox", { name: tAccount("activity_choice.search") }).fill(lea.name);
  const row = page.getByRole("row", { name: new RegExp(lea.name) });
  await expect(row.getByText(tAccount("activity_choice.nothing"))).toBeVisible();
  await expect(page).toHaveURL(new RegExp(`q=${lea.name}`));
  await row.getByRole("checkbox").check();
  await page.getByRole("button", { name: tAccount("activity_choice.for") }).click();
  const dialog = page.getByRole("dialog", { name: tAccount("activity_choice.for.title", { n: 1 }) });
  await dialog.getByRole("radio", { name: "Friday" }).check();
  await expectAccessible(page);
  await dialog.getByRole("button", { name: tAccount("activity_choice.for.submit") }).click();
  await expect(row.getByText("Friday")).toBeVisible();
  const saved = page.waitForEvent("download");
  await page.getByRole("link", { name: tAccount("activity_choice.export") }).click();
  expect((await saved).suggestedFilename()).toBe(`Day ${name}.csv`);
  await lea.page.goto(address(module));
  await expect(lea.page.getByRole("radio", { name: "Friday" })).toBeChecked();

  await page.goto(`${address(module)}/settings`);
  const named = page.getByRole("switch", { name: tAccount("activity_choice.setting.named"), exact: true });
  await named.check();
  await page.getByRole("button", { name: tAccount("builder.module.save"), exact: true }).click();
  await expect(page.getByRole("alert").filter({ hasText: tAccount("activity_choice.refused.names_promised") }).first(), "who answered was told otherwise").toBeVisible();
  await expectAccessible(page);
  await named.uncheck();

  await page.goto(`${address(module)}/answers`);
  await row.getByRole("checkbox").check();
  await page.getByRole("button", { name: tAccount("activity_choice.remove") }).click();
  const asked = page.getByRole("dialog", { name: tAccount("activity_choice.remove.title", { n: 1 }) });
  await asked.getByRole("button", { name: tAccount("activity_choice.remove") }).click();
  await expect(row.getByText(tAccount("activity_choice.nothing"))).toBeVisible();
  await change(page, "PUT", `/activity_choice/choices/${module.id}/people/answers`, { accounts: [lea.id], options: [monday!.id] });
});

test("a person who was given more time answers a choice that closed, and the rest do not", async ({ page, browser, undo }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const [lea, max] = await Promise.all(["Lea", "Max"].map((who) => created(page, browser, `${who}${stamp()}`)));
  undo(() => takeAway(page, lea!.email));
  undo(() => takeAway(page, max!.email));
  await enrol(page, await wayInto(page, undo, course, { name }), [lea!.id, max!.id]);
  const module = await add("activity_choice", `Topic ${name}`, { options: options(["Bridges", 0], ["Dams", 0]), closes_at: "2001-01-01T10:00:00Z" });

  await page.goto(`${address(module)}/exceptions`);
  await page.getByRole("button", { name: tAccount("exceptions.add") }).click();
  const dialog = page.getByRole("dialog", { name: tAccount("exceptions.add") });
  await dialog.getByRole("searchbox", { name: tAccount("exceptions.person.search") }).fill(lea!.name);
  await dialog.getByRole("radio", { name: lea!.name }).check();
  await dialog.getByLabel(tAccount("exceptions.value.closes_at")).fill("2090-01-01T10:00");
  await dialog.getByRole("textbox", { name: tAccount("exceptions.reason") }).fill("Agreed with the teacher");
  await dialog.getByRole("button", { name: tAccount("exceptions.save") }).click();
  await expect(page.getByRole("listitem").filter({ hasText: lea!.name })).toContainText("Agreed with the teacher");

  await max!.page.goto(address(module));
  await expect(max!.page.getByRole("radio", { name: "Dams" })).toBeDisabled();
  await lea!.page.goto(address(module));
  await lea!.page.getByRole("radio", { name: "Dams" }).check();
  await lea!.page.getByRole("button", { name: t("activity_choice.send") }).click();
  await expect(lea!.page.getByText(t("activity_choice.mine"), { exact: true })).toBeVisible();
});
