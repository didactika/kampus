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
import { courseTab, enrol, expectAccessible, firstCourse, moreOfCourse, SOON, stamp, t as english, tAccount as t, wayInto } from "./support";

/** An id nothing has. */
const NOTHING = "00000000-0000-7000-8000-000000000000";

/** The status a page answers with. */
async function status(page: Page, path: string): Promise<number> {
  return (await page.goto(path))!.status();
}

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
