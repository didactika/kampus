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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/**
 * The frame of a course: its tabs stay on every page, each to whoever may use it; what does not exist answers so, and
 * the addresses that changed lead to the new ones.
 */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { act, change, courseTab, editMode, enrol, expectAccessible, firstCourse, moreOfCourse, read, self, SOON, stamp, t as english, tAccount as t, wayInto } from "./support";

/** An id nothing has. */
const NOTHING = "00000000-0000-7000-8000-000000000000";

/** The status a page answers with. */
async function status(page: Page, path: string): Promise<number> {
  return (await page.goto(path))!.status();
}

/** A course of the test alone; its id. It is deleted when the test ends. */
async function ownCourse(page: Page, undo: (back: () => Promise<unknown>) => void): Promise<string> {
  const word = stamp();
  const { campus } = await self(page);
  const [category] = await read<readonly { readonly id: string }[]>(page, `/courses/campuses/${campus}/categories`);
  const { id } = await change<{ readonly id: string }>(page, "POST", `/courses/categories/${category!.id}/courses`, { short_name: `E2E-${word}`, full_name: `E2E course ${word}` });
  undo(async () => {
    const { version } = await read<{ readonly version: number }>(page, `/courses/courses/${id}`);
    await change(page, "PUT", `/courses/courses/${id}/state`, { to: "deletion_scheduled" }, { "If-Match": `"${version}"` });
  });
  return id;
}

/** A section added to a course. */
const section = (page: Page, course: string, title: string) => change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/sections`, { title });

/** A page added to a section. */
const addPage = (page: Page, to: string, title: string) => change<{ readonly id: string }>(page, "POST", `/activities/sections/${to}/course-modules`, { type: "activities.page", title, settings: {} });

test("a teacher goes from one page of a course to any other by its tabs, and the course stays around them", async ({ page }) => {
  const course = await firstCourse(page);
  const name = await page.getByRole("heading", { level: 1 }).innerText();
  for (const place of ["settings", "participants", "grades", "activities", "progress"]) {
    await courseTab(page, place).click();
    await expect(page).toHaveURL(new RegExp(`/courses/${course}/${place}$`), SOON);
    await expect(courseTab(page, place)).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("link", { name, exact: true }).first()).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
  }
  for (const place of ["calendar", "permissions", "log", "bin"]) {
    await (await moreOfCourse(page)).getByRole("menuitem", { name: t(`course.page.${place}`), exact: true }).click();
    await expect(page).toHaveURL(new RegExp(`/courses/${course}/${place}$`), SOON);
    await expect(page.getByRole("link", { name, exact: true }).first()).toBeVisible();
  }
  await courseTab(page, "itself").click();
  await expect(page.getByRole("heading", { level: 1, name, exact: true })).toBeVisible(SOON);
});

test("the tabs of a course are used with the keyboard", async ({ page }) => {
  const course = await firstCourse(page);
  await courseTab(page, "activities").focus();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`/courses/${course}/activities$`), SOON);
  const more = page.getByRole("navigation", { name: t("course.pages") }).getByRole("button");
  await more.focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("menu", { name: t("nav.more") });
  await expect(menu.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(more).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`/courses/${course}/permissions$`), SOON);
});

test("a learner has the tabs of what is theirs, with a page of their own grades and one of their own progress", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const course = await firstCourse(page);
  const learner = await person("Iris");
  await enrol(page, await wayInto(page, undo, course, { name: `E2E ${stamp()}` }), [learner.id]);
  const own = learner.page;
  const pages = own.getByRole("navigation", { name: english("course.pages") });
  await own.goto(`/courses/${course}`);
  await expect(pages.getByRole("link", { name: english("course.page.grades") })).toBeVisible(SOON);
  for (const place of ["settings", "participants"]) await expect(pages.getByRole("link", { name: english(`course.page.${place}`) })).toHaveCount(0);
  for (const [place, title] of [["grades", "grades.mine"], ["progress", "progress.mine"]] as const) {
    await pages.getByRole("link", { name: english(`course.page.${place}`) }).click();
    await expect(own.getByRole("heading", { level: 1, name: english(title) })).toBeVisible(SOON);
    for (const colorScheme of ["light", "dark"] as const) {
      await own.emulateMedia({ colorScheme });
      await own.reload();
      await expectAccessible(own);
    }
    await own.setViewportSize({ width: 320, height: 800 });
    expect(await own.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    await own.setViewportSize({ width: 1280, height: 720 });
  }

  // What a learner may not open is as if it were not there, and nothing says that it is.
  for (const place of ["settings", "participants", "permissions", "log", "bin"]) expect(await status(own, `/courses/${course}/${place}`), place).toBe(404);
  await expect(own.getByRole("heading", { level: 1, name: english("notfound.title") })).toBeVisible();
  for (const path of ["/admin", "/admin/people", "/admin/system/tasks"]) expect(await status(own, path), path).toBe(404);
});

test("a course, a tab, an activity or a page of the administration that does not exist answers 404", async ({ page }) => {
  const course = await firstCourse(page);
  for (const path of [`/courses/${NOTHING}`, `/courses/${NOTHING}/grades`, `/courses/${course}/nothing`, `/courses/${course}/grades/nothing`, `/courses/${course}/activities/${NOTHING}`, "/admin/nothing", "/admin/people/nothing/at-all", `/admin/roles/${NOTHING}`, "/admin/settings/nothing"]) {
    expect(await status(page, path), path).toBe(404);
    await expect(page.getByRole("heading", { level: 1, name: t("notfound.title") }), path).toBeVisible();
  }
  await page.goto(`/courses/${course}/nothing`);
  await expect(courseTab(page, "itself")).toBeVisible();
  await expectAccessible(page);
});

test("the addresses a course had in the administration lead to its tabs", async ({ page }) => {
  const course = await firstCourse(page);
  for (const [before, now] of [["", "/settings"], ["?tab=settings", "/settings?tab=settings"], ["?tab=roles", "/permissions"], ["?tab=permissions", "/permissions?tab=permissions"], ["?tab=activity", "/log"]] as const) {
    expect(await status(page, `/admin/courses/${course}${before}`), before).toBe(200);
    expect(new URL(page.url()).pathname, before).toBe(`/courses/${course}${now.split("?")[0]!}`);
    if (now.includes("tab=permissions")) await expect(page).toHaveURL(/tab=permissions/);
  }
});

test("the index of a course goes with the person from one activity to another, and stays open or closed as they leave it", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const course = await firstCourse(page);
  const index = page.getByRole("navigation", { name: t("course.index") });
  const button = page.getByRole("button", { name: t("course.index") });
  await expect(index).toBeVisible();
  const activities = index.locator(`a[href^="/courses/${course}/activities/"]`);
  test.skip((await activities.count()) < 2, "the course has fewer than two activities");
  await activities.first().click();
  await expect(activities.first()).toHaveAttribute("aria-current", "page", SOON);
  await activities.nth(1).click();
  await expect(activities.nth(1)).toHaveAttribute("aria-current", "page", SOON);
  await expect(activities.first()).not.toHaveAttribute("aria-current", "page");
  await expectAccessible(page);

  await button.focus();
  await page.keyboard.press("Enter");
  await expect(index).toHaveCount(0);
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await page.reload();
  await expect(button).toBeVisible();
  await expect(index).toHaveCount(0);
  await button.click();
  await expect(index).toBeVisible();

  // Pages that are not of the content have no index, and no button for it.
  await courseTab(page, "grades").click();
  await expect(page).toHaveURL(/\/grades$/, SOON);
  await expect(button).toHaveCount(0);

  // On a narrow window it opens over the page and goes away once an activity is chosen.
  await page.setViewportSize({ width: 390, height: 800 });
  await page.goto(`/courses/${course}`);
  await expect(index).toHaveCount(0);
  await button.click();
  await expect(index).toBeVisible();
  await activities.first().click();
  await expect(page).toHaveURL(/\/activities\//, SOON);
  await expect(index).toHaveCount(0);
});

test("an activity keeps the frame of its course and has its own tabs: what it shows, its settings and, under more, its permissions", async ({ page, undo }) => {
  test.setTimeout(120_000);
  const course = await ownCourse(page, undo);
  const { id } = await addPage(page, (await section(page, course, "One")).id, "First");
  const address = `/courses/${course}/activities/${id}`;
  const own = page.getByRole("navigation", { name: t("activity.pages") });
  await page.goto(address);
  await expect(courseTab(page, "grades")).toBeVisible();
  await expect(own.getByRole("link", { name: t("activity.page.itself") })).toHaveAttribute("aria-current", "page");

  await own.getByRole("link", { name: t("course.page.settings") }).click();
  await expect(page).toHaveURL(`${address}/settings`, SOON);
  await expect(page.getByRole("region", { name: t("builder.module.access") })).toBeVisible();
  for (const colorScheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme });
    await page.reload();
    await expect(own).toBeVisible();
    await expectAccessible(page);
  }

  // Its three parts are saved together, and the page then has nothing to save.
  const save = page.getByRole("button", { name: t("builder.module.save") });
  await page.getByRole("textbox", { name: t("builder.module.title") }).fill("Welcome");
  await page.getByRole("checkbox", { name: t("builder.rule.view") }).check();
  await save.click();
  await expect(page.getByRole("heading", { level: 1, name: "Welcome", exact: true })).toBeVisible(SOON);
  await expect(save).toHaveCount(0);
  expect(await read(page, `/progress/course-modules/${id}/rules`)).toEqual(["view"]);
  await page.getByRole("checkbox", { name: t("builder.rule.view") }).uncheck();
  await page.getByRole("button", { name: t("changes.discard") }).click();
  await expect(page.getByRole("checkbox", { name: t("builder.rule.view") })).toBeChecked();

  await own.getByRole("button", { name: t("nav.more") }).click();
  await page.getByRole("menuitem", { name: t("builder.permissions") }).click();
  await expect(page).toHaveURL(`${address}/permissions`, SOON);
  await page.setViewportSize({ width: 320, height: 800 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);

  // It limits nothing and is not graded, so it has no exceptions and no grades.
  for (const place of ["exceptions", "history", "nothing"]) expect(await status(page, `${address}/${place}`), place).toBe(404);
});

test("the content of a course is edited where it is read: named in place, hidden, moved to another section and dragged", async ({ page, undo }) => {
  test.setTimeout(120_000);
  const id = await ownCourse(page, undo);
  const [one, two] = [await section(page, id, "One"), await section(page, id, "Two")];
  await addPage(page, one.id, "First");
  await addPage(page, one.id, "Second");
  type Module = { readonly title: string; readonly section: string; readonly visibility: { readonly mode: string } };
  const modules = () => read<readonly Module[]>(page, `/activities/courses/${id}/course-modules`);
  const inside = async (of: string) => (await modules()).filter((module) => module.section === of).map((module) => module.title);
  const list = (name: string) => page.getByRole("list", { name: t("builder.modules.of", { name }), exact: true });

  await page.goto(`/courses/${id}`);
  await editMode(page).check();
  await expect(list("One")).toBeVisible(SOON);
  await expectAccessible(page);

  // Named in place with the keyboard, and left as it was with Escape.
  await list("One").getByRole("button", { name: t("builder.rename", { name: "First" }) }).focus();
  await page.keyboard.press("Enter");
  await page.keyboard.type("Nothing");
  await page.keyboard.press("Escape");
  await expect(list("One").getByRole("link", { name: "First", exact: true })).toBeVisible();
  await list("One").getByRole("button", { name: t("builder.rename", { name: "First" }) }).click();
  await page.keyboard.type("Welcome");
  await page.keyboard.press("Enter");
  await expect(list("One").getByRole("link", { name: "Welcome", exact: true })).toBeVisible(SOON);
  await expect.poll(() => inside(one.id)).toEqual(["Welcome", "Second"]);

  await act(list("One"), "Welcome", "builder.hide");
  await expect.poll(async () => (await modules()).find((module) => module.title === "Welcome")!.visibility.mode, SOON).toBe("hidden");
  await expect(list("One").getByText(t("builder.hidden"))).toBeVisible(SOON);

  await act(list("One"), "Welcome", "builder.move");
  const moving = page.getByRole("dialog", { name: t("builder.move.title", { name: "Welcome" }) });
  await moving.getByRole("combobox", { name: t("builder.move.where") }).click();
  await page.getByRole("option", { name: "Two", exact: true }).click();
  await moving.getByRole("button", { name: t("builder.move.do"), exact: true }).click();
  await expect.poll(() => inside(two.id), SOON).toEqual(["Welcome"]);
  await expect(list("Two").getByRole("link", { name: "Welcome", exact: true })).toBeVisible(SOON);

  await list("One").getByRole("listitem").filter({ hasText: "Second" }).dragTo(list("Two").getByRole("listitem").first());
  await expect.poll(() => inside(two.id), SOON).toEqual(["Second", "Welcome"]);

  // The blocks around the content are arranged in the same mode, and the course is read again without it.
  await expect(page.getByRole("toolbar", { name: t("dashboard.tools") })).toBeVisible();
  await editMode(page).uncheck();
  await expect(list("Two")).toHaveCount(0);
});

test("the activities of a course are counted alike at its head, in its content and while it is edited, without what is shown in the content", async ({ page, undo }) => {
  const course = await ownCourse(page, undo);
  const { id } = await section(page, course, "One");
  await addPage(page, id, "First");
  const { id: second } = await addPage(page, id, "Second");
  await change(page, "POST", `/activities/sections/${id}/course-modules`, { type: "activity_label", title: "Reminder", settings: { content: "<p>Bring the map.</p>" } });
  await page.goto(`/courses/${course}`);
  const count = page.getByRole("main").getByText(t("course.section.count", { n: 2 }), { exact: true });
  await expect(count, "at the head and in the section").toHaveCount(2);
  await editMode(page).check(SOON);
  await expect(page.getByRole("list", { name: t("builder.modules.of", { name: "One" }) }).getByRole("listitem")).toHaveCount(3);
  await expect(count, "also while it is edited").toHaveCount(2);

  // What arranges the widgets says what it does, and asks before it does it.
  await page.getByRole("toolbar", { name: t("dashboard.tools") }).getByRole("button", { name: t("dashboard.reset") }).click();
  await page.getByRole("dialog", { name: t("dashboard.reset.title") }).getByRole("button", { name: t("dashboard.cancel") }).click();
  await editMode(page).uncheck();

  // On a narrow screen each way to the activities around has its side.
  await addPage(page, id, "Third, with a name that does not fit in half of a narrow screen");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(`/courses/${course}/activities/${second}`);
  const around = page.getByRole("navigation", { name: t("activity.around") }).getByRole("link");
  await expect(around).toHaveCount(2);
  const [before, after] = await Promise.all([around.first().boundingBox(), around.last().boundingBox()]);
  expect(after!.y, "side by side").toBe(before!.y);
  expect(before!.width).toBeLessThan(after!.width + 1);
  expect(after!.x).toBeGreaterThan(before!.x + before!.width);
});
