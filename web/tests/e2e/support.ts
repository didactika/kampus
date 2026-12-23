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


/**
 * What every end-to-end test shares: the texts of the client, the account and the accessibility check. Pages before
 * signing in speak the language of the browser (English); pages of the account speak the language of its profile,
 * which the sign-in of the tests reads and keeps.
 */

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page } from "@playwright/test";
import fs from "node:fs";

import { translator } from "../../src/i18n/bundles";

/** The texts of the pages before signing in, in English. */
export const t = translator("en");

/** Where the sign-in of the tests keeps the language of the profile of the account. */
export const LANGUAGE_FILE = ".e2e-results/language.txt";

/** The texts of the pages of the account, in the language of its profile; English when it has none. */
export const tAccount: typeof t = (key, values) => {
  const language = fs.existsSync(LANGUAGE_FILE) ? fs.readFileSync(LANGUAGE_FILE, "utf8").trim() : "";
  return translator(language || "en")(key, values);
};

/** The account the tests sign in with. */
export function account(): { readonly user: string; readonly password: string } {
  const user = process.env["KAMPUS_E2E_USER"];
  const password = process.env["KAMPUS_E2E_PASSWORD"];
  if (!user || !password) throw new Error("set KAMPUS_E2E_USER and KAMPUS_E2E_PASSWORD");
  return { user, password };
}

/** Checks that the page has no WCAG 2.2 AA violations, once what is appearing has its final colours. */
export async function expectAccessible(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const ending = document.getAnimations().filter((animation) => animation.effect?.getComputedTiming().endTime !== Infinity);
    await Promise.allSettled(ending.map((animation) => animation.finished));
  });
  const result = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"]).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

/** The pages of the client with an address of their own, for the account of the tests. */
export const PAGES: readonly string[] = [
  "/",
  "/courses",
  "/calendar",
  "/calendar?view=week",
  "/calendar?view=agenda",
  "/messages",
  "/admin/communication/notifications",
  "/notifications",
  "/notifications/preferences",
  "/account",
  "/account?tab=security",
  "/account?tab=access",
  "/account?tab=privacy",
  "/admin/privacy/requests",
  "/admin/privacy/holds",
  "/admin/privacy/retention",
  "/admin/privacy/policies",
  "/admin",
  "/admin/settings/identity",
  "/admin/roles",
  "/admin/roles/check",
  "/admin/people",
  "/admin/courses",
  "/admin/courses/grading",
  "/admin/people/methods",
  "/admin/people/groups",
  "/admin/settings/courses",
  "/admin/settings/customise",
  "/admin/appearance/theme",
  "/admin/appearance/menus",
  "/admin/appearance/templates",
  "/admin/appearance/templates?kind=courses.course",
  "/admin/appearance/catalogue",
  "/admin/appearance/terms",
  "/admin/appearance/features",
  "/admin/appearance/fields",
  "/admin/appearance/languages",
  "/admin/automation/rules",
  "/admin/automation/packages",
];

/** The pages of a course that whoever teaches it opens, in every tab. */
export function coursePages(course: string): readonly string[] {
  return ["/calendar", "/participants", "/participants?tab=methods", "/participants?tab=requests", "/participants?tab=groups", "/content", "/grades", "/grades?tab=setup", "/grades?tab=scales", "/grades?tab=exports", "/progress", "/progress?tab=criteria"].map((page) => `/courses/${course}${page}`);
}
