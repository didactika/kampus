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

/** A slow connection: what the server drew stays in sight while the code of the page comes, and what is written in it too. */

import { expect, test, type Page } from "@playwright/test";

import { firstCourse, tAccount as t } from "./support";

/** How long each part of the code of the client takes to come, in milliseconds. */
const DELAY = 1_200;

/** Opens a page whose code comes slowly and writes in a search of it at once: it is kept, in the field that was there. */
async function keepsWhatIsWritten(page: Page, path: string, label: string): Promise<void> {
  await page.goto(path, { waitUntil: "commit" });
  const field = page.getByRole("searchbox", { name: label });
  await field.waitFor();
  const drawn = await field.elementHandle();
  await field.fill("zz");
  await page.waitForLoadState("load");
  await page.waitForTimeout(DELAY * 3);
  expect(await drawn!.evaluate((node) => node.isConnected), `${path} was drawn again`).toBe(true);
  await expect(field).toHaveValue("zz");
}

test("what is written while a page loads slowly is kept", async ({ page }) => {
  test.setTimeout(120_000);
  const course = await firstCourse(page);
  await page.goto("/admin/courses");
  const category = new URL((await page.locator('a[href*="category="]').first().getAttribute("href"))!, page.url()).searchParams.get("category")!;
  await page.route("**/_next/static/**", async (route) => {
    await new Promise((done) => setTimeout(done, DELAY));
    await route.continue().catch(() => undefined);
  });
  await keepsWhatIsWritten(page, "/admin/people", t("admin.people.search"));
  await expect(page.getByText(t("admin.people.none"))).toBeVisible();
  await keepsWhatIsWritten(page, `/admin/courses/categories/${category}?tab=roles`, t("admin.account.search"));
  await keepsWhatIsWritten(page, `/courses/${course}/participants`, t("participants.search"));
  await keepsWhatIsWritten(page, `/courses/${course}/progress`, t("tracking.search"));
  await page.unrouteAll({ behavior: "ignoreErrors" });
});
