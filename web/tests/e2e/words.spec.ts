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

/** What a course is told in: its own language and its own words, in the pages of the course and nowhere else. */

import { expect } from "@playwright/test";

import { translator } from "../../src/i18n/bundles";
import { test } from "./fixtures";
import { change, expectAccessible, read, self, SOON, stamp, tAccount as t } from "./support";

/** What a course calls its sections in each language, and how its editor then offers to add one. */
const TOPICS = {
  en: { singular: "topic", plural: "topics", gender: null, add: "Add a topic" },
  es: { singular: "tema", plural: "temas", gender: "masculine", add: "Añadir un tema" },
} as const;

test("a course is told in the language it is given in and with its own words, and the bar in that of the reader", async ({ page, undo }) => {
  const { campus } = await self(page);
  const { installed } = await read<{ readonly installed: readonly string[] }>(page, "/customise/languages");
  await page.goto("/courses");
  const own = (await page.locator("html").getAttribute("lang"))!;
  const other = own === "es" ? "en" : "es";
  test.skip(!installed.includes(other), "the campus speaks one language");

  const [category] = await read<readonly { readonly id: string }[]>(page, `/courses/campuses/${campus}/categories`);
  const word = stamp();
  type Course = { readonly id: string; readonly scope: string; readonly version: number };
  const course = await change<Course>(page, "POST", `/courses/categories/${category!.id}/courses`, { short_name: `E2E-${word}`, full_name: `E2E course ${word}`, language_code: other });
  undo(async () => {
    const { version } = await read<Course>(page, `/courses/courses/${course.id}`);
    await change(page, "PUT", `/courses/courses/${course.id}/state`, { to: "deletion_scheduled" }, { "If-Match": `"${version}"` });
  });
  const { add, ...topic } = TOPICS[other];
  await change(page, "PUT", `/customise/scopes/${course.scope}/terms/courses.section`, { language: other, ...topic });

  await page.goto(`/courses/${course.id}/content`);
  const main = page.getByRole("main");
  await expect(main.getByRole("heading", { level: 1, name: translator(other)("builder.title") })).toBeVisible(SOON);
  await expect(main.getByRole("button", { name: add, exact: true })).toBeVisible();
  await expect(main.locator(`[lang="${other}"]`).first()).toBeAttached();
  await expect(page.locator("html")).toHaveAttribute("lang", other);
  await expect(page.getByRole("button", { name: t("nav.account"), exact: true })).toBeVisible();
  await expectAccessible(page);

  await page.goto("/courses");
  await expect(page.getByRole("heading", { level: 1, name: t("courses.title") })).toBeVisible(SOON);
  await expect(page.locator("html")).toHaveAttribute("lang", own);
});
