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
/** An assignment: work written, handed in and taken back by a learner, and read, graded and given back by who teaches. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { furnished, type Made } from "./section";
import { change, enrol, expectAccessible, read, t, tAccount, wayInto } from "./support";

/** Hands in a text as somebody, through the API. */
const handIn = (learner: Page, module: Made, text: string) => change(learner, "PUT", `/activity_assignment/assignments/${module.id}/work`, { text: `<p>${text}</p>`, files: [], declared: false, hand_in: true }, { "If-Match": '"0"' });

test("a learner writes, keeps a draft, hands in with a file, takes it back and reads the grade", async ({ page, undo, person }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const lea = await person("Lea");
  await enrol(page, await wayInto(page, undo, course, { name }), [lea.id]);
  const module = await add("activity_assignment", `Essay ${name}`, { about: "<p>Tell your summer.</p>", hand_in: "both", max_words: 5, file_kinds: "txt", drafts: true, declaration: true, max_grade: 10, pass_grade: 5 });

  const learner = lea.page;
  await learner.goto(address(module));
  const standing = learner.getByRole("region", { name: t("activity_assignment.standing") }).first();
  const send = learner.getByRole("button", { name: t("activity_assignment.hand_in"), exact: true });
  await expect(learner.getByText("Tell your summer.")).toBeVisible();
  await expect(standing.getByText(t("activity_assignment.standing.none"))).toBeVisible();
  await expect(send, "there is nothing to hand in").toBeDisabled();
  await expectAccessible(learner);

  const text = learner.getByRole("textbox", { name: t("activity_assignment.text") });
  await text.fill("One two three four five six");
  await expect(learner.getByText(t("activity_assignment.lack.words", { n: 5 }))).toBeVisible();
  await text.fill("The sea and the hills");
  await expect(learner.getByText(t("activity_assignment.lack.declaration"))).toBeVisible();
  await learner.getByRole("button", { name: t("activity_assignment.draft.save") }).click();
  await expect(standing.getByText(t("activity_assignment.standing.draft"))).toBeVisible();

  const files = learner.locator('input[type="file"]');
  await files.setInputFiles({ name: "photo.exe", mimeType: "application/octet-stream", buffer: Buffer.from("no") });
  await expect(learner.getByRole("alert").filter({ hasText: t("activity_assignment.refused.kind", { kinds: "txt" }) })).toBeVisible();
  await files.setInputFiles({ name: "notes.txt", mimeType: "text/plain", buffer: Buffer.from("Notes of the summer") });
  await expect(learner.getByRole("button", { name: t("activity_assignment.file.remove.of", { name: "notes.txt" }) })).toBeVisible();
  await learner.getByRole("checkbox").check();
  await send.click();
  await expect(standing.getByText(t("activity_assignment.standing.submitted"))).toBeVisible();
  await expect(learner.getByRole("button", { name: t("activity_assignment.file.save.of", { name: "notes.txt" }) })).toBeVisible();
  await expect(text).toHaveCount(0);
  await expectAccessible(learner);

  await learner.getByRole("button", { name: t("activity_assignment.take_back") }).click();
  await expect(standing.getByText(t("activity_assignment.standing.draft"))).toBeVisible();
  await expect(text).toHaveText("The sea and the hills");
  await send.click();
  await expect(standing.getByText(t("activity_assignment.standing.submitted"))).toBeVisible();

  const { version } = await read<{ readonly version: number }>(page, `/activity_assignment/assignments/${module.id}/submissions/${lea.id}`);
  await change(page, "PUT", `/activity_assignment/assignments/${module.id}/submissions/${lea.id}/grade`, { work_version: version, value: "7.5", feedback: "<p>Well told.</p>", files: [] }, { "If-Match": '"0"' });
  await learner.reload();
  await expect(standing.getByText(t("activity_assignment.standing.graded"))).toBeVisible();
  await expect(standing.getByText(t("activity_assignment.grade.of", { value: "7.5", max: "10" }))).toBeVisible();
  await expect(learner.getByText("Well told.")).toBeVisible();
  await expect(learner.getByText(t("activity_assignment.passed"), { exact: true })).toBeVisible();
  await expect(learner.getByRole("link", { name: t("activity_assignment.submissions"), exact: true }), "the work of others is of who teaches").toHaveCount(0);
});

test("a teacher grades one after another with the keyboard, and gives work back", async ({ page, undo, person }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const [ada, bea, cleo] = [await person("Ada"), await person("Bea"), await person("Cleo")];
  await enrol(page, await wayInto(page, undo, course, { name }), [ada.id, bea.id, cleo.id]);
  const module = await add("activity_assignment", `Report ${name}`, { hand_in: "text", max_grade: 10 });
  await handIn(ada.page, module, "The work of Ada");
  await handIn(bea.page, module, "The work of Bea");

  await page.goto(address(module));
  await page.getByRole("link", { name: tAccount("activity_assignment.submissions"), exact: true }).click();
  await page.getByRole("searchbox", { name: tAccount("activity_assignment.search") }).fill(cleo.name);
  await expect(page.getByRole("row", { name: new RegExp(cleo.name) }).getByText(tAccount("activity_assignment.standing.none"))).toBeVisible();
  await expect(page.getByRole("row", { name: new RegExp(ada.name) })).toHaveCount(0);
  await expectAccessible(page);

  await page.getByRole("link", { name: tAccount("activity_assignment.grade.go"), exact: true }).click();
  await expect(page.getByRole("heading", { name: ada.name })).toBeVisible();
  await expect(page.getByText("The work of Ada")).toBeVisible();
  await expect(page.getByText(tAccount("activity_assignment.place", { place: "1", total: "2" }))).toBeVisible();
  await expectAccessible(page);
  const grade = page.getByLabel(tAccount("activity_assignment.grade.field", { max: "10" }));
  await grade.fill("11");
  await expect(page.getByText(tAccount("activity_assignment.failed.grade.range", { max: "10" }))).toBeVisible();
  await grade.fill("8");
  await page.getByRole("textbox", { name: tAccount("activity_assignment.feedback") }).fill("Clear and complete");
  await page.keyboard.press("Control+Enter");

  await expect(page.getByRole("heading", { name: bea.name })).toBeVisible();
  await expect(grade, "the grade of the next one is written at once").toBeFocused();
  await expect(grade).toHaveValue("");
  await page.getByRole("button", { name: tAccount("activity_assignment.give_back") }).click();
  const dialog = page.getByRole("dialog", { name: tAccount("activity_assignment.give_back.title", { name: bea.name }) });
  await dialog.getByRole("textbox").fill("Add your sources");
  await expectAccessible(page);
  await dialog.getByRole("button", { name: tAccount("activity_assignment.give_back.submit"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_assignment.standing.returned")).first()).toBeVisible();

  await page.getByRole("link", { name: tAccount("activity_assignment.all") }).click();
  await expect(page.getByText(tAccount("activity_assignment.none.to_grade"))).toBeVisible();

  await ada.page.goto(address(module));
  await expect(ada.page.getByText("Clear and complete")).toBeVisible();
  await bea.page.goto(address(module));
  await expect(bea.page.getByText(t("activity_assignment.returned.note", { note: "Add your sources" }))).toBeVisible();
  await expect(bea.page.getByRole("button", { name: t("activity_assignment.hand_in"), exact: true })).toBeEnabled();
});

test("a teacher grades several in the list and with a sheet, and takes the work of everybody", async ({ page, undo, person }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const [ada, bea, cleo] = [await person("Ada"), await person("Bea"), await person("Cleo")];
  await enrol(page, await wayInto(page, undo, course, { name }), [ada.id, bea.id, cleo.id]);
  const module = await add("activity_assignment", `Diary ${name}`, { hand_in: "text", max_grade: 10 });
  await handIn(bea.page, module, "The work of Bea");
  await handIn(ada.page, module, "The work of Ada");

  await page.goto(address(module));
  await page.getByRole("link", { name: tAccount("activity_assignment.submissions"), exact: true }).click();
  await page.getByRole("button", { name: tAccount("activity_assignment.date"), exact: true }).click();
  await expect(page.locator("tbody th").first(), "who handed in first").toContainText(bea.name);

  await page.getByRole("button", { name: tAccount("activity_assignment.quick"), exact: true }).click();
  const grade = (whose: string) => page.getByRole("textbox", { name: tAccount("activity_assignment.quick.of", { name: whose }) });
  await grade(bea.name).fill("12");
  await expect(page.getByText(tAccount("activity_assignment.refused.out_of_range", { max: "10" }))).toBeVisible();
  await grade(bea.name).fill("7,5");
  await grade(bea.name).press("Enter");
  await expect(grade(ada.name), "the next one is written at once").toBeFocused();
  await grade(ada.name).fill("9");
  await expectAccessible(page);
  await page.getByRole("region", { name: tAccount("activity_assignment.quick"), exact: true }).getByRole("button", { name: tAccount("activity_assignment.save"), exact: true }).click();
  await expect(page.getByText(tAccount("activity_assignment.quick.saved", { n: 2 }))).toBeVisible();
  await page.getByRole("button", { name: tAccount("activity_assignment.quick.end"), exact: true }).click();
  await expect(page.getByRole("row", { name: new RegExp(bea.name) }).getByText(tAccount("activity_assignment.standing.graded"))).toBeVisible();

  const more = page.getByRole("button", { name: tAccount("activity_assignment.more"), exact: true });
  await more.click();
  const zip = page.waitForEvent("download");
  await page.getByRole("menuitem", { name: tAccount("activity_assignment.archive") }).click();
  expect((await zip).suggestedFilename()).toMatch(/^Diary.*\.zip$/);
  await more.click();
  await page.getByRole("menuitem", { name: tAccount("activity_assignment.sheet.in") }).click();
  const dialog = page.getByRole("dialog", { name: tAccount("activity_assignment.sheet.in") });
  const sheet = `id;grade\n${cleo.id};6\n${ada.id};9\n${bea.id};a lot\n`;
  await dialog.locator('input[type="file"]').setInputFiles({ name: "grades.csv", mimeType: "text/csv", buffer: Buffer.from(sheet) });
  await expect(dialog.getByRole("cell", { name: cleo.name })).toBeVisible();
  await expect(dialog.getByText(tAccount("activity_assignment.wrong.no_number", { written: "a lot" }))).toBeVisible();
  await expect(dialog.getByText(tAccount("activity_assignment.sheet.same", { n: 1 }))).toBeVisible();
  await expectAccessible(page);
  await dialog.getByRole("button", { name: tAccount("activity_assignment.sheet.save", { n: 1 }), exact: true }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole("row", { name: new RegExp(cleo.name) }).getByText(tAccount("activity_assignment.grade.of", { value: "6", max: "10" }))).toBeVisible();
});

test("a teacher closes handing in for one person, and gives them more time from the list", async ({ page, undo, person }) => {
  test.setTimeout(90_000);
  const { course, name, add, address } = await furnished(page, undo);
  const [ada, bea] = [await person("Ada"), await person("Bea")];
  await enrol(page, await wayInto(page, undo, course, { name }), [ada.id, bea.id]);
  const module = await add("activity_assignment", `Poem ${name}`, { hand_in: "text", max_grade: 10, due_at: "2090-01-15T09:00:00Z" });
  await page.goto(address(module));
  await page.getByRole("link", { name: tAccount("activity_assignment.submissions"), exact: true }).click();
  const row = page.getByRole("row", { name: new RegExp(ada.name) });
  const choose = async (key: string) => {
    await row.getByRole("button", { name: tAccount("activity_assignment.actions.of", { name: ada.name }) }).click();
    await page.getByRole("menuitem", { name: tAccount(key) }).click();
  };
  await choose("activity_assignment.dates.close");
  await expect(row.getByText(tAccount("activity_assignment.own.closed"))).toBeVisible();
  const send = ada.page.getByRole("button", { name: t("activity_assignment.hand_in"), exact: true });
  await ada.page.goto(address(module));
  await expect(ada.page.getByText(t("activity_assignment.closed.ended")).first()).toBeVisible();
  await expect(send).toHaveCount(0);
  await expectAccessible(page);

  await choose("activity_assignment.dates.open.until");
  const dialog = page.getByRole("dialog", { name: tAccount("activity_assignment.dates.title", { name: ada.name }) });
  await expect(dialog.getByLabel(tAccount("activity_assignment.dates.due_at")), "the date they have now").toHaveValue(/^2090-01-15T/);
  await dialog.getByLabel(tAccount("activity_assignment.dates.cutoff_at")).fill("2089-01-01T10:00");
  await dialog.getByRole("button", { name: tAccount("activity_assignment.dates.save") }).click();
  await expect(page.getByText(tAccount("activity_assignment.dates.invalid"))).toBeVisible();
  await dialog.getByLabel(tAccount("activity_assignment.dates.cutoff_at")).fill("");
  await dialog.getByLabel(tAccount("activity_assignment.dates.due_at")).fill("2091-02-20T10:00");
  await expectAccessible(page);
  await dialog.getByRole("button", { name: tAccount("activity_assignment.dates.save") }).click();
  await expect(dialog).toHaveCount(0);
  await expect(row.getByText(/2091/)).toBeVisible();
  await ada.page.reload();
  await expect(send).toBeVisible();
  await expect(page.getByRole("row", { name: new RegExp(bea.name) }).getByText(/209[01]/)).toHaveCount(0);
});
