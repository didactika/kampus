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

/** Every page is read and used in a narrow window: nothing is wider than it, except what scrolls inside its own region. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { change, coursePages, firstCourse, PAGES, read, self, t } from "./support";

/** The narrowest window a page is used in, and the one of a tablet. */
const WIDTHS = [320, 768] as const;
/** The folder where a picture of each page is kept to be looked at; none unless it is asked for. */
const SHOTS = process.env["KAMPUS_E2E_SHOTS"];

/** What sticks out of the window, or is a control nobody can reach, at the width the page has now. */
function outside(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const width = document.documentElement.clientWidth;
    const scrolls = (element: Element | null): boolean => {
      for (let at = element; at && at !== document.body; at = at.parentElement) {
        const { overflowX, position } = getComputedStyle(at);
        if (overflowX !== "visible" || position === "fixed") return true;
      }
      return false;
    };
    const found = [...document.querySelectorAll("body *")]
      .filter((element) => {
        const box = element.getBoundingClientRect();
        return box.width > 1 && box.height > 1 && (box.right > width + 1 || box.left < -1) && !scrolls(element);
      })
      .map((element) => `${element.tagName.toLowerCase()} "${(element.getAttribute("aria-label") ?? element.textContent ?? "").trim().slice(0, 40)}"`);
    if (document.documentElement.scrollWidth > width + 1) found.unshift(`the page is ${document.documentElement.scrollWidth} wide in ${width}`);
    return found.slice(0, 5);
  });
}

/** Opens a page at every width and checks that all of it is within reach. */
async function fits(page: Page, path: string): Promise<void> {
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 800 });
    const answer = await page.goto(path);
    if (answer?.status() === 404) return;
    await page.waitForLoadState("networkidle");
    if (SHOTS) await page.screenshot({ path: `${SHOTS}/${width}${path.replace(/[0-9a-f-]{36}/g, "id").replace(/[^a-z0-9]+/gi, "-")}.png`, fullPage: true });
    expect.soft(await outside(page), `${path} at ${width}`).toEqual([]);
  }
}

for (const path of PAGES) {
  test(`${path} fits a narrow window`, async ({ page }) => fits(page, path));
}

test("the pages of a course fit a narrow window", async ({ page }) => {
  test.setTimeout(120_000);
  const course = await firstCourse(page);
  for (const path of [`/courses/${course}`, ...coursePages(course)]) await fits(page, path);
});

test("the pages of a course given in the longest language fit a narrow window", async ({ page }) => {
  test.setTimeout(120_000);
  const { campus } = await self(page);
  const { items } = await read<{ readonly items: readonly { readonly id: string; readonly language_code: string | null }[] }>(page, `/courses/campuses/${campus}/catalogue`);
  const course = items.find((one) => one.language_code === "es")?.id;
  test.skip(!course, "the campus gives no course in Spanish");
  for (const path of [`/courses/${course}`, ...coursePages(course!)]) await fits(page, path);
});

test("the bar shows the name of the campus and its places whole in the longest language", async ({ page, person }) => {
  const reader = await person("Bar");
  const profile = await page.request.get(`/api/v1/users/accounts/${reader.id}/profile`);
  await change(page, "PUT", `/users/accounts/${reader.id}/profile`, { display_name: reader.name, language_code: "es" }, { "If-Match": profile.headers()["etag"] ?? '"0"' });
  const own = reader.page;
  for (const width of [1200, 1280, 1536]) {
    await own.setViewportSize({ width, height: 800 });
    await own.goto("/");
    await own.waitForLoadState("networkidle");
    const cut = await own.locator("header").evaluate((bar) =>
      [...bar.querySelectorAll<HTMLElement>("nav a, nav button, a[href='/'] span, label span")]
        .filter((part) => part.textContent && part.scrollWidth > part.clientWidth + 1 && getComputedStyle(part).overflow === "hidden")
        .map((part) => part.textContent),
    );
    expect.soft(cut, `cut at ${width}`).toEqual([]);
    expect.soft(await outside(own), `out of sight at ${width}`).toEqual([]);
  }
});

test("the tab of the administration that is open is in sight in a narrow window, and the others are in the menu of the tabs", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await page.goto("/admin/system/tasks");
  const tabs = page.getByRole("navigation", { name: t("admin.sections") });
  await expect(tabs.locator('[aria-current="page"]')).toBeInViewport({ ratio: 1 });
  await expect(tabs.locator('[aria-current="page"]')).toHaveText(t("admin.tab.system"));
  await tabs.getByRole("button", { name: t("nav.more") }).click();
  await page.getByRole("menuitem", { name: t("admin.tab.people"), exact: true }).click();
  await expect(page).toHaveURL(/\/admin\?tab=people$/);
  await expect(page.getByRole("main").getByRole("link", { name: t("admin.page.groups") })).toBeVisible();
});
