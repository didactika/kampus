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


/** Every page of the client meets WCAG 2.2 AA, in the scheme of its project (light and dark). */

import { test } from "@playwright/test";

import { expect } from "@playwright/test";

import { expectAccessible, t } from "./support";

for (const path of ["/", "/courses", "/calendar", "/calendar?view=week", "/calendar?view=agenda", "/messages", "/admin/communication/notifications", "/notifications", "/notifications/preferences", "/account", "/account?tab=security", "/account?tab=access", "/account?tab=privacy", "/admin/privacy/requests", "/admin/privacy/holds", "/admin/privacy/retention", "/admin/privacy/policies", "/admin", "/admin/settings/identity", "/admin/roles", "/admin/roles/check", "/admin/people", "/admin/courses", "/admin/people/methods", "/admin/people/groups", "/admin/settings/courses", "/admin/settings/customise", "/admin/appearance/theme", "/admin/appearance/menus", "/admin/appearance/templates", "/admin/appearance/templates?kind=courses.course", "/admin/appearance/catalogue", "/admin/appearance/terms", "/admin/appearance/features", "/admin/appearance/fields", "/admin/appearance/languages", "/admin/automation/rules", "/admin/automation/packages"]) {
  test(`${path} has no WCAG 2.2 AA violations and no error in the browser`, async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(path);
    await page.waitForLoadState("networkidle");
    await expectAccessible(page);
    expect(errors, "the page renders on the server as in the browser").toEqual([]);
  });
}

test("the home being arranged has no WCAG 2.2 AA violations", async ({ page }) => {
  await page.goto("/");
  await page.waitForLoadState("networkidle");
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  test.skip(!(await mode.isVisible()), "the account cannot arrange the home");
  await mode.check();
  await page.getByRole("list", { name: t("grid.label") }).waitFor();
  await page.getByRole("group").first().focus();
  try {
    await expectAccessible(page);
  } finally {
    await mode.uncheck();
  }
});

test("a course has no WCAG 2.2 AA violations", async ({ page }) => {
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await page.waitForLoadState("networkidle");
  await expectAccessible(page);
});

test("a category and a course of the administration, in every tab, have no WCAG 2.2 AA violations", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/admin/courses");
  await page.getByRole("navigation", { name: t("admin.courses.tree") }).getByRole("link").first().click();
  await page.getByRole("link", { name: t("admin.courses.category.edit") }).click();
  const category = page.url().split("?")[0]!;
  await page.goto("/admin/courses");
  await page.getByRole("navigation", { name: t("admin.courses.tree") }).getByRole("link").first().click();
  // A course is looked at too when the first category has one.
  const course = page.locator('table a[href^="/admin/courses/"]').first();
  const pages = [category];
  if (await course.isVisible()) {
    await course.click();
    pages.push(page.url().split("?")[0]!);
  }
  for (const base of pages) {
    for (const tab of ["", "?tab=roles", "?tab=permissions", "?tab=settings"]) {
      await page.goto(`${base}${tab}`);
      await page.waitForLoadState("networkidle");
      await expectAccessible(page);
    }
  }
  expect(errors, "the pages render on the server as in the browser").toEqual([]);
});

test("the participants, the grades, the progress and the editor of the content of a course, in every tab, have no WCAG 2.2 AA violations", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  const course = page.url().split("/courses/")[1]!;
  for (const path of [`/courses/${course}/calendar`, `/courses/${course}/participants`, `/courses/${course}/participants?tab=methods`, `/courses/${course}/participants?tab=requests`, `/courses/${course}/participants?tab=groups`, `/courses/${course}/content`, `/courses/${course}/grades`, `/courses/${course}/grades?tab=setup`, `/courses/${course}/grades?tab=exports`, `/courses/${course}/progress`, `/courses/${course}/progress?tab=criteria`]) {
    const answer = await page.goto(path);
    if (answer?.status() === 404) continue;
    expect(answer?.status(), `${path} renders`).toBeLessThan(400);
    await page.waitForLoadState("networkidle");
    await expectAccessible(page);
  }
  expect(errors, "the pages render on the server as in the browser").toEqual([]);
});

for (const path of ["/sign-in", "/recovery", "/invitation#token=check", "/recovery/complete", "/email/confirm#token=check"]) {
  test(`${path} before signing in has no WCAG 2.2 AA violations`, async ({ browser }) => {
    const context = await browser.newContext({ storageState: { cookies: [], origins: [] }, colorScheme: test.info().project.use.colorScheme });
    const page = await context.newPage();
    await page.goto(`${test.info().project.use.baseURL}${path}`);
    await page.waitForLoadState("networkidle");
    await expectAccessible(page);
    await context.close();
  });
}
