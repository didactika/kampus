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

/** The materials of a course: a folder with its files, a text among the activities, a link, a file and starting again. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { act, change, editMode, expectAccessible, firstCourse, read, remove, stamp, t, tAccount } from "./support";

/** A course module as the API gives it. */
interface Made {
  readonly id: string;
  readonly scope: string;
}

/** A section of its own in the first course, with what a test adds to it, taken away when the test ends. */
async function furnished(page: Page, undo: (what: () => Promise<unknown>) => void) {
  const course = await firstCourse(page);
  test.skip(!(await editMode(page).isVisible()), "the account does not build this course");
  const name = `E2E ${stamp()}`;
  const section = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/sections`, { title: name });
  undo(() => remove(page, `/courses/sections/${section.id}`));
  const add = async (type: string, title: string, settings: object = {}): Promise<Made> => {
    const made = await change<Made>(page, "POST", `/activities/sections/${section.id}/course-modules`, { type, title, settings });
    undo(async () => {
      await change(page, "DELETE", `/activities/course-modules/${made.id}`);
      await change(page, "DELETE", `/activities/course-modules/${made.id}/bin`);
    });
    return made;
  };
  return { course, name, add, address: (module: Made) => `/courses/${course}/activities/${module.id}` };
}

test("a teacher fills a folder where everybody reads it, and it is downloaded whole", async ({ page, undo }) => {
  const { add, address } = await furnished(page, undo);
  const module = await add("activity_folder", `Readings ${stamp()}`, { about: "<p>Before the first session.</p>" });
  await page.goto(address(module));
  const files = page.getByRole("region", { name: t("activity_folder.files") });
  const row = (name: string) => files.getByRole("button", { name, exact: true });
  const menu = async (name: string, action: string) => {
    await files.getByRole("button", { name: t("activity_folder.actions.of", { name }), exact: true }).click();
    await page.getByRole("menuitem", { name: t(action), exact: true }).click();
  };
  await expect(files.getByText(t("activity_folder.empty"))).toBeVisible();
  await expect(files.getByRole("link", { name: t("activity_folder.archive") })).toHaveCount(0);

  await files.getByRole("button", { name: t("activity_folder.create"), exact: true }).click();
  const naming = page.getByRole("dialog", { name: t("activity_folder.create") });
  await naming.getByLabel(t("activity_folder.name.label")).fill("Unit/1");
  await naming.getByRole("button", { name: t("activity_folder.create.submit") }).click();
  await expect(naming.getByText(t("activity_folder.name.refused"))).toBeVisible();
  await naming.getByLabel(t("activity_folder.name.label")).fill("Unit 1");
  await naming.getByRole("button", { name: t("activity_folder.create.submit") }).click();
  await expect(naming).toBeHidden();
  await expect(files.getByText("Unit 1", { exact: true })).toBeVisible();

  await menu("Unit 1", "activity_folder.add");
  const adding = page.getByRole("dialog", { name: t("activity_folder.add") });
  await expectAccessible(page);
  await adding.locator("input[type=file]").setInputFiles([
    { name: "Reading.txt", mimeType: "text/plain", buffer: Buffer.from("one") },
    { name: "Notes.txt", mimeType: "text/plain", buffer: Buffer.from("two") },
  ]);
  const inside = () => read<{ readonly entries: readonly { readonly path: string }[] }>(page, `/activity_folder/folders/${module.id}`).then((folder) => folder.entries.map((one) => one.path));
  await expect.poll(inside).toEqual(["Unit 1", "Unit 1/Notes.txt", "Unit 1/Reading.txt"]);
  await adding.getByRole("button", { name: t("activity_folder.add.done") }).click();
  await expect(files.getByText("Reading.txt")).toBeVisible();

  await menu("Notes.txt", "activity_folder.move");
  const moving = page.getByRole("dialog", { name: t("activity_folder.move.title", { name: "Notes.txt" }) });
  await expect(moving.getByText(t("activity_folder.first"))).toBeVisible();
  await moving.getByRole("button", { name: t("activity_folder.move.submit") }).click();
  await expect.poll(inside).toEqual(["Notes.txt", "Unit 1", "Unit 1/Reading.txt"]);
  await expect(moving).toBeHidden();
  await menu("Notes.txt", "activity_folder.rename");
  const renaming = page.getByRole("dialog", { name: t("activity_folder.rename.title", { name: "Notes.txt" }) });
  await renaming.getByLabel(t("activity_folder.name.label")).fill("Glossary.txt");
  await renaming.getByRole("button", { name: t("activity_folder.rename") }).click();
  await expect(files.getByText("Glossary.txt")).toBeVisible();
  await expectAccessible(page);

  const saved = page.waitForEvent("download");
  await files.getByRole("link", { name: t("activity_folder.archive") }).click();
  expect((await saved).suggestedFilename()).toMatch(/^Readings .*\.zip$/);

  await row("Unit 1").click();
  await expect(files.getByText("Reading.txt")).toBeHidden();
  await menu("Unit 1", "activity_folder.delete");
  const deleting = page.getByRole("dialog", { name: t("activity_folder.delete.title", { name: "Unit 1" }) });
  await expect(deleting.getByText(t("activity_folder.delete.inside", { n: 1 }))).toBeVisible();
  await deleting.getByRole("button", { name: t("activity_folder.delete"), exact: true }).click();
  await expect.poll(inside).toEqual(["Glossary.txt"]);
});

test("a label is read among the activities of the course, and has no page of its own", async ({ page, undo }) => {
  const { course, name, add, address } = await furnished(page, undo);
  const words = `Bring the map ${stamp()}`;
  const label = await add("activity_label", "Reminder", { content: `<h3>Before you begin</h3><p>${words}</p>` });
  const reading = await add("activities.page", `Reading ${name}`, { content: "<p>Chapter one.</p>" });
  await page.goto(address(label));
  await expect(page).toHaveURL(new RegExp(`/courses/${course}(#|$)`));
  const opening = page.getByRole("button", { name: new RegExp(name) }).last();
  if ((await opening.getAttribute("aria-expanded")) !== "true") await opening.click();
  await expect(page.getByRole("main").getByText(words)).toBeVisible();
  await expect(page.getByRole("link", { name: "Reminder" })).toHaveCount(0);
  await expectAccessible(page);
  await page.goto(`${address(label)}/settings`);
  await expect(page.getByRole("heading", { level: 1, name: "Reminder" }), "whoever teaches changes it as any other").toBeVisible();
  await page.goto(address(reading));
  await expect(page.getByRole("heading", { level: 1, name: `Reading ${name}` })).toBeVisible();
  await expect(page.getByRole("link", { name: /Reminder/ })).toHaveCount(0);
});

test("a link opens as its teacher chose, and what is not an address is not kept", async ({ page, undo }) => {
  const { name, add, address } = await furnished(page, undo);
  const module = await add("activity_link", `Museum ${name}`, { address: "https://museum.example.org/visit", opens: "inside", about: "<p>Choose three works.</p>" });
  await page.goto(address(module));
  const link = page.getByRole("main").getByRole("link", { name: t("activity_link.open.apart") });
  await expect(link).toHaveAttribute("href", "https://museum.example.org/visit");
  await expect(link).toHaveAttribute("target", "_blank");
  await expect(page.getByText(t("activity_link.refused", { site: "museum.example.org" })), "whoever teaches knows why it is not seen inside").toBeVisible();
  await expect(page.locator("main iframe")).toHaveCount(0);
  await expectAccessible(page);
  const now = await read<{ readonly version: number; readonly title: string; readonly settings: object }>(page, `/activities/course-modules/${module.id}`);
  const refused = await page.request.put(`/api/v1/activities/course-modules/${module.id}`, {
    headers: { "X-Kampus": "1", "If-Match": `"${now.version}"` },
    data: { title: now.title, settings: { ...now.settings, address: "javascript:alert(1)" } },
  });
  expect(refused.status()).toBe(422);
});

test("a file is offered only to download when its teacher chooses it", async ({ page, undo }) => {
  const { name, add, address } = await furnished(page, undo);
  const module = await add("activities.file", `Programme ${name}`, { display: "download" });
  const body = Buffer.from("programme");
  const upload = await change<{ readonly id: string }>(page, "POST", "/files/uploads", { area: "activities.material", scope: module.scope, name: "programme.txt", size: body.length });
  await page.request.put(`/api/v1/files/uploads/${upload.id}`, { headers: { "X-Kampus": "1", "Content-Type": "application/octet-stream" }, data: body });
  const file = await change<{ readonly id: string }>(page, "POST", `/files/uploads/${upload.id}`);
  await change(page, "PUT", `/activities/course-modules/${module.id}/file`, { file: file.id });
  await page.goto(address(module));
  await expect(page.getByRole("button", { name: t("activity.file.open") })).toHaveCount(0);
  await expect(page.getByRole("button", { name: t("activity.file.download") })).toBeVisible();
  const { url } = await change<{ readonly url: string }>(page, "POST", `/files/files/${file.id}/url?download=true`);
  expect(url).toMatch(/response-content-disposition=attachment|download=true/);
});

test("an activity starts again from its menu, after saying what is lost", async ({ page, undo }) => {
  const { course, name, add } = await furnished(page, undo);
  const title = `Reading ${name}`;
  const module = await add("activities.page", title, { content: "<p>Chapter one.</p>" });
  await change(page, "PUT", `/progress/course-modules/${module.id}/rules`, { kinds: ["view"] });
  await page.goto(`/courses/${course}/content`);
  await act(page.getByRole("region", { name, exact: true }), title, "builder.reset");
  const asked = page.getByRole("dialog", { name: tAccount("builder.reset.title", { name: title }) });
  await expect(asked.getByText(tAccount("builder.reset.lead"))).toBeVisible();
  await expectAccessible(page);
  const reset = page.waitForResponse((answer) => answer.url().endsWith(`/activities/course-modules/${module.id}/reset`));
  await asked.getByRole("button", { name: tAccount("builder.reset"), exact: true }).click();
  expect((await reset).status()).toBe(200);
  await expect(asked).toBeHidden();
  await expect(page.getByText(tAccount("builder.reset.done"))).toBeVisible();
});
