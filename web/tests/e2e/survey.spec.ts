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

/** A survey: its questions written by whoever teaches, answered by those of the course, and what they say. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { created, takeAway } from "./people";
import { furnished } from "./section";
import { change, enrol, expectAccessible, stamp, t, tAccount, wayInto } from "./support";

/** The questions of a visit: whether they came and, for whoever did, a step about it. */
function visit() {
  const option = (text: string, value: string | null = null) => ({ id: crypto.randomUUID(), text, value });
  const yes = option("Yes");
  const came = { id: crypto.randomUUID(), kind: "choice", text: "Did you come to the visit?", required: true, options: [yes, option("No")] };
  const about = { id: crypto.randomUUID(), kind: "section", text: "About the visit", depends: { question: came.id, option: yes.id } };
  const rated = { id: crypto.randomUUID(), kind: "rating", text: "How was it?", options: [option("Poor", "1"), option("Good", "2"), option("Very good", "3")] };
  const change = { id: crypto.randomUUID(), kind: "text", text: "What would you change?" };
  return { questions: [came, about, rated, change], came, yes, rated, change };
}

/** Writes the questions of a survey just made. */
const write = (page: Page, module: string, questions: readonly object[]) => change(page, "PUT", `/activity_survey/surveys/${module}/questions`, { questions }, { "If-Match": '"1"' });

test("a learner answers by steps, finds what they wrote and sends it without their name", async ({ page, browser, undo }) => {
  const { course, name, add, address } = await furnished(page, undo);
  const lea = await created(page, browser, `Lea${stamp()}`);
  undo(() => takeAway(page, lea.email));
  await enrol(page, await wayInto(page, undo, course, { name }), [lea.id]);
  const module = await add("activity_survey", `Visit ${name}`, { about: "<p>It takes a minute.</p>" });
  await write(page, module.id, visit().questions);

  const learner = lea.page;
  await learner.goto(address(module));
  await expect(learner.getByText(t("activity_survey.anonymous.told"))).toBeVisible();
  const send = learner.getByRole("button", { name: t("activity_survey.send") });
  await send.click();
  await expect(learner.getByText(t("activity_survey.wrong.required")), "it says what is missing").toBeVisible();
  await learner.getByRole("radio", { name: "Yes" }).check();
  await expect(learner.getByText(t("activity_survey.step", { n: 1, total: 2 })), "the answer brings another step").toBeVisible();
  await expectAccessible(learner);
  await learner.getByRole("button", { name: t("activity_survey.next") }).click();
  await learner.getByRole("group", { name: /What would you change/ }).getByRole("textbox").fill("The hour");
  await expect(learner.getByText(t("activity_survey.kept"))).toBeVisible();

  await learner.reload();
  await expect(learner.getByRole("radio", { name: "Yes" }), "what was written is there").toBeChecked();
  await learner.getByRole("button", { name: t("activity_survey.next") }).click();
  await expect(learner.getByRole("group", { name: /What would you change/ }).getByRole("textbox")).toHaveValue("The hour");
  await learner.getByRole("radio", { name: "Very good" }).check();
  await expectAccessible(learner);
  await send.click();
  await expect(learner.getByRole("button", { name: t("activity_survey.send") })).toHaveCount(0);
  await expect(learner.getByRole("button", { name: t("activity_survey.change") }), "an anonymous answer is not changed").toHaveCount(0);

  await page.goto(`${address(module)}/results`);
  await expect(page.getByText(tAccount("activity_survey.few.anonymous")), "one answer would tell who gave it").toBeVisible();
});

test("a teacher writes questions, one that depends on another, and uses them again from a template", async ({ page, undo }) => {
  const { name, add, address } = await furnished(page, undo);
  const [first, second] = [await add("activity_survey", `First ${name}`), await add("activity_survey", `Second ${name}`)];
  await page.goto(address(first));
  await page.getByRole("link", { name: tAccount("activity_survey.write") }).click();
  const start = async (kind: Parameters<typeof tAccount>[0]) => {
    await page.getByRole("button", { name: tAccount("activity_survey.add"), exact: true }).click();
    await page.getByRole("menuitem", { name: tAccount(kind) }).click();
  };
  await start("activity_survey.kind.choice");
  await page.getByRole("textbox", { name: tAccount("activity_survey.field.text") }).fill("Do you need a computer?");
  await page.getByRole("textbox", { name: tAccount("activity_survey.option.n", { n: 1 }), exact: true }).fill("Yes");
  await page.getByRole("textbox", { name: tAccount("activity_survey.option.n", { n: 2 }), exact: true }).fill("No");
  await start("activity_survey.kind.text");
  await page.getByRole("button", { name: tAccount("activity_survey.save"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_survey.fix.text")), "a question without its text is not saved").toBeVisible();
  await page.getByRole("textbox", { name: tAccount("activity_survey.field.text") }).fill("What for?");
  await page.getByRole("combobox", { name: tAccount("activity_survey.field.depends") }).click();
  await page.getByRole("option", { name: "Yes", exact: true }).click();
  await expectAccessible(page);
  await page.getByRole("button", { name: tAccount("activity_survey.save"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_survey.saved"))).toBeVisible();
  await expect(page.getByText(tAccount("activity_survey.depends.badge"))).toBeVisible();

  await page.getByRole("button", { name: tAccount("activity_survey.more"), exact: true }).click();
  await page.getByRole("menuitem", { name: tAccount("activity_survey.template.keep") }).click();
  const keep = page.getByRole("dialog", { name: tAccount("activity_survey.template.keep") });
  await keep.getByRole("textbox", { name: tAccount("activity_survey.template.name") }).fill(`Needs ${name}`);
  await keep.getByRole("button", { name: tAccount("activity_survey.save") }).click();
  await expect(page.getByText(tAccount("activity_survey.template.kept"))).toBeVisible();

  await page.goto(`${address(second)}/questions`);
  await page.getByRole("button", { name: tAccount("activity_survey.more"), exact: true }).click();
  await page.getByRole("menuitem", { name: tAccount("activity_survey.template.use") }).click();
  const use = page.getByRole("dialog", { name: tAccount("activity_survey.template.use") });
  await expectAccessible(page);
  await use.getByRole("button", { name: tAccount("activity_survey.template.add.of", { name: `Needs ${name}` }) }).click();
  await expect(page.getByRole("heading", { name: "Do you need a computer?" })).toBeVisible();
  await page.getByRole("button", { name: tAccount("activity_survey.save"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_survey.saved"))).toBeVisible();

  await page.getByRole("button", { name: tAccount("activity_survey.more"), exact: true }).click();
  await page.getByRole("menuitem", { name: tAccount("activity_survey.template.use") }).click();
  await use.getByRole("button", { name: tAccount("activity_survey.template.delete.of", { name: `Needs ${name}` }) }).click();
  await page.getByRole("dialog", { name: tAccount("activity_survey.template.delete.title", { name: `Needs ${name}` }) }).getByRole("button", { name: tAccount("activity_survey.delete") }).click();
  await expect(use.getByText(`Needs ${name}`)).toHaveCount(0);
});

test("a teacher reads the results, reminds those who are missing and takes the answers away", async ({ page, browser, undo }) => {
  const { course, name, add, address } = await furnished(page, undo);
  const [lea, max] = await Promise.all(["Lea", "Max"].map((who) => created(page, browser, `${who}${stamp()}`)));
  undo(() => takeAway(page, lea!.email));
  undo(() => takeAway(page, max!.email));
  await enrol(page, await wayInto(page, undo, course, { name }), [lea!.id, max!.id]);
  const module = await add("activity_survey", `Opinion ${name}`, { anonymous: false });
  const { questions, came, yes, rated, change: text } = visit();
  await write(page, module.id, questions);
  const answers = [{ question: came.id, options: [yes.id] }, { question: rated.id, options: [rated.options[2]!.id] }, { question: text.id, text: "The hour" }];
  await change(lea!.page, "POST", `/activity_survey/surveys/${module.id}/responses`, { answers });

  await page.goto(address(module));
  await page.getByRole("link", { name: tAccount("activity_survey.results"), exact: true }).click();
  await expect(page.getByRole("heading", { name: "Did you come to the visit?" })).toBeVisible();
  await expect(page.getByText(tAccount("activity_survey.stat.mean"))).toBeVisible();
  await page.getByText(tAccount("activity_survey.texts")).first().click();
  await expect(page.getByText("The hour")).toBeVisible();
  await expectAccessible(page);
  await page.getByRole("button", { name: tAccount("activity_survey.remind"), exact: true }).click();
  await page.getByRole("dialog").getByRole("button", { name: tAccount("activity_survey.remind"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_survey.reminded"))).toBeVisible();
  await expect.poll(async () => JSON.stringify(await (await max!.page.request.get("/api/v1/notify/inbox")).json()), { message: "whoever is missing is told" }).toContain("activity_survey.reminder");
  const saved = page.waitForEvent("download");
  await page.getByRole("link", { name: tAccount("activity_survey.export") }).click();
  expect((await saved).suggestedFilename()).toBe(`Opinion ${name}.csv`);

  await page.goto(`${address(module)}/responses`);
  await page.getByRole("searchbox", { name: tAccount("activity_survey.search") }).fill(max!.name);
  await expect(page.getByRole("row", { name: new RegExp(max!.name) }).getByText(tAccount("activity_survey.nothing"))).toBeVisible();
  await page.getByRole("searchbox", { name: tAccount("activity_survey.search") }).fill(lea!.name);
  await page.getByRole("row", { name: new RegExp(lea!.name) }).getByRole("button", { name: tAccount("activity_survey.see.of", { name: lea!.name }) }).click();
  await expect(page.getByRole("dialog").getByText("The hour")).toBeVisible();
  await expectAccessible(page);
  await page.getByRole("dialog").getByRole("button", { name: tAccount("activity_survey.response.delete") }).click();
  await page.getByRole("dialog", { name: tAccount("activity_survey.response.delete.title") }).getByRole("button", { name: tAccount("activity_survey.response.delete") }).click();
  await expect(page.getByText(tAccount("activity_survey.response.deleted"))).toBeVisible();
  await lea!.page.goto(address(module));
  await expect(lea!.page.getByRole("radio", { name: "Yes" }), "with a name, it may be answered again").toBeVisible();
});
