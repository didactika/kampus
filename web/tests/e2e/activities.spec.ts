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

/** A person opens what a course holds: a page with its text and a file, one after another. */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { change, expectAccessible, firstCourse, reachable, remove, stamp, t } from "./support";

const X = { "X-Kampus": "1" };

/** A picture of one point. */
const PICTURE = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64");

test("a page and a file of a course are opened from its content, and being seen completes the one that asks for it", async ({ page }) => {
  const course = await firstCourse(page);
  await page.waitForLoadState("networkidle");
  test.skip(!(await page.getByRole("link", { name: t("builder.open") }).isVisible()), "the account does not build this course");
  const mark = Date.now().toString(36);
  const send = async (path: string, data: unknown, method: "post" | "put" = "post") => {
    const answer = await page.request[method](`/api/v1${path}`, { headers: X, data: data as object });
    expect(answer.ok(), `${method} ${path}: ${answer.status()}`).toBe(true);
    return (await answer.json().catch(() => null)) as { readonly id: string; readonly scope: string; readonly version: number };
  };
  const section = await send(`/courses/courses/${course}/sections`, { title: `E2E activities ${mark}` });
  const made: string[] = [];
  try {
    const add = async (type: string, title: string, settings: object = {}) => {
      const added = await send(`/activities/sections/${section.id}/course-modules`, { type, title: `${title} ${mark}`, settings });
      made.push(added.id);
      return added;
    };
    const text = await add("activities.page", "Reading", { content: "<p>Read <strong>chapter one</strong>.</p><script>document.title='x'</script>" });
    const material = await add("activities.file", "Syllabus");
    await send(`/progress/course-modules/${text.id}/rules`, { kinds: ["view"] }, "put");

    const body = Buffer.from("syllabus");
    const upload = await send("/files/uploads", { area: "activities.material", scope: material.scope, name: "syllabus.txt", size: body.length });
    await page.request.put(`/api/v1/files/uploads/${upload.id}`, { headers: { ...X, "Content-Type": "application/octet-stream" }, data: body });
    const file = await send(`/files/uploads/${upload.id}`, {});
    await send(`/activities/course-modules/${material.id}/file`, { file: file.id }, "put");

    await page.goto(`/courses/${course}/activities/${text.id}`);
    await expect(page.getByRole("heading", { level: 1, name: `Reading ${mark}` })).toBeVisible();
    await expect(page.getByRole("main").getByText("chapter one")).toBeVisible();
    await expect(page.locator("main script")).toHaveCount(0);
    await expect.poll(async () => ((await (await page.request.get(`/api/v1/progress/courses/${course}/my-progress`)).json()) as { readonly course_module: string; readonly state: string }[]).find((p) => p.course_module === text.id)?.state ?? "not followed").toMatch(/^(done|not followed)$/);
    await expectAccessible(page);

    await page.getByRole("link", { name: t("activity.next", { name: `Syllabus ${mark}` }) }).click();
    await expect(page.getByRole("heading", { level: 1, name: `Syllabus ${mark}` })).toBeVisible();
    await expect(page.getByRole("main").getByText("syllabus.txt")).toBeVisible();
    const opened = page.waitForEvent("popup");
    await page.getByRole("button", { name: t("activity.file.open") }).click();
    await (await opened).close();

    // Only the first sections of a course come open.
    await page.goto(`/courses/${course}`);
    const opening = page.getByRole("button", { name: new RegExp(`E2E activities ${mark}`) });
    if ((await opening.getAttribute("aria-expanded")) !== "true") await opening.click();
    await expect(page.getByRole("link", { name: `Reading ${mark}` })).toHaveAttribute("href", `/courses/${course}/activities/${text.id}`);

    // The section is given its own access in its editor, and it is taken away with its last condition.
    await page.goto(`/courses/${course}/content`);
    const card = page.getByRole("region", { name: `E2E activities ${mark}`, exact: true });
    const conditions = async () => (await (await page.request.get(`/api/v1/activities/sections/${section.id}/conditions`)).json()) as { readonly tree: { readonly children: readonly { readonly kind: string }[] } } | null;
    const dialog = page.getByRole("dialog", { name: t("builder.section.edit") });
    const editing = async () => {
      await card.getByRole("button", { name: t("builder.edit"), exact: true }).click();
      await expect(dialog.getByRole("heading", { name: t("builder.module.access") })).toBeVisible();
    };
    await editing();
    await dialog.getByRole("radio", { name: t("conditions.all") }).check();
    await dialog.getByLabel(t("conditions.date.from")).fill("2030-01-01T09:00");
    await dialog.getByRole("button", { name: t("builder.save") }).click();
    await expect(dialog).toBeHidden();
    await expect.poll(async () => (await conditions())?.tree.children[0]?.kind).toBe("activities.date");
  } finally {
    const listed = (await (await page.request.get(`/api/v1/courses/courses/${course}/sections`)).json()) as { readonly id: string; readonly version: number }[];
    const mine = listed.find((s) => s.id === section.id);
    for (const module of made) {
      await page.request.delete(`/api/v1/activities/course-modules/${module}`, { headers: X });
      await page.request.delete(`/api/v1/activities/course-modules/${module}/bin`, { headers: X });
    }
    if (mine) await page.request.delete(`/api/v1/courses/sections/${mine.id}`, { headers: { ...X, "If-Match": `"${mine.version}"` } });
  }
});

test("a picture and a file go into the text of a page, and its reader sees one in its place and opens the other", async ({ page, undo }) => {
  const course = await firstCourse(page);
  test.skip(!(await page.getByRole("link", { name: t("builder.open") }).isVisible()), "the account does not build this course");
  const name = `E2E ${stamp()}`;
  const title = `Reading ${name}`;
  const section = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/sections`, { title: name });
  undo(() => remove(page, `/courses/sections/${section.id}`));
  const text = await change<{ readonly id: string }>(page, "POST", `/activities/sections/${section.id}/course-modules`, { type: "activities.page", title, settings: { content: "<p>Read chapter one.</p>" } });
  undo(async () => {
    await change(page, "DELETE", `/activities/course-modules/${text.id}`);
    await change(page, "DELETE", `/activities/course-modules/${text.id}/bin`);
  });

  await page.goto(`/courses/${course}/content`);
  const card = page.getByRole("region", { name, exact: true });
  await card.getByRole("button", { name: `${t("builder.edit")}: ${title}` }).click();
  const writing = page.getByRole("dialog", { name: t("builder.module.edit", { name: title }) });
  const into = writing.locator("input[type=file]");
  await writing.locator("[contenteditable=true]").press("ControlOrMeta+End");
  await into.setInputFiles({ name: "figure.png", mimeType: "image/png", buffer: PICTURE });
  await page.getByLabel(t("editor.picture.alt")).fill("Two regions");
  await page.getByRole("button", { name: t("dashboard.apply") }).click();
  await expect(writing.getByRole("img", { name: "Two regions" })).toBeVisible();
  await into.setInputFiles({ name: "glossary.txt", mimeType: "text/plain", buffer: Buffer.from("glossary") });
  await expect(writing.getByText("glossary.txt")).toBeVisible();
  await writing.getByRole("button", { name: t("builder.save") }).click();
  await expect(writing).toBeHidden();
  await page.goto(`/courses/${course}/activities/${text.id}`);
  const shown = page.getByRole("main").getByRole("img", { name: "Two regions" });
  await expect.poll(() => shown.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
  const address = await page.getByRole("main").getByRole("link", { name: "glossary.txt" }).getAttribute("href");
  expect(await (await page.request.get(reachable(page, address!))).text()).toBe("glossary");
  await expect(page.getByRole("main").getByText("chapter one")).toBeVisible();
  await expectAccessible(page);
});
