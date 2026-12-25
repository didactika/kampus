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
import { expect, type Locator, type Page } from "@playwright/test";
import fs from "node:fs";

import { translator } from "../../src/i18n/bundles";

/** The texts of a language. One that does not exist fails at once: the page would be searched for its code, to no end. */
function textsOf(language: string): ReturnType<typeof translator> {
  const told = translator(language);
  return (key, values) => {
    const text = told(key, values);
    if (text === key) throw new Error(`no text is called ${key}`);
    return text;
  };
}

/** The texts of the pages before signing in, in English. */
export const t = textsOf("en");

/** Where the sign-in of the tests keeps the language of the profile of the account. */
export const LANGUAGE_FILE = ".e2e-results/language.txt";

/** The texts of the pages of the account, in the language of its profile; English when it has none. */
export const tAccount: typeof t = (key, values) => {
  const language = fs.existsSync(LANGUAGE_FILE) ? fs.readFileSync(LANGUAGE_FILE, "utf8").trim() : "";
  return textsOf(language || "en")(key, values);
};

/** What every change says to the API. */
export const CHANGE = { "X-Kampus": "1" };

/** How long the tests wait for something the server does, well under the time of a test. */
export const SOON = { timeout: 15_000 };

/** A word no other test uses, for the names of what a test makes. */
export function stamp(): string {
  return `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 5)}`;
}

/** Reads something of the API as the person signed in. */
export async function read<T>(page: Page, path: string): Promise<T> {
  const answer = await page.request.get(`/api/v1${path}`);
  expect(answer.ok(), `${path} answers ${answer.status()}`).toBe(true);
  return (await answer.json()) as T;
}

/** Changes something through the API as the person signed in, failing with what the server says. */
export async function change<T = unknown>(page: Page, method: "POST" | "PUT" | "PATCH" | "DELETE", path: string, data?: unknown, headers: Readonly<Record<string, string>> = {}): Promise<T> {
  const answer = await page.request.fetch(`/api/v1${path}`, { method, headers: { ...CHANGE, ...headers }, ...(data === undefined ? {} : { data }) });
  const body = await answer.text();
  expect(answer.ok(), `${method} ${path} answers ${answer.status()}: ${body}`).toBe(true);
  return (body ? JSON.parse(body) : undefined) as T;
}

/** Deletes something at the version it is at now; what is no longer there is left so. */
export async function remove(page: Page, path: string): Promise<void> {
  const now = await page.request.get(`/api/v1${path}`);
  if (now.status() === 404) return;
  const { version } = (await now.json()) as { readonly version: number };
  await change(page, "DELETE", path, undefined, { "If-Match": `"${version}"` });
}

/**
 * The link of a file at the address the tests use: the links the campus answers itself are signed for its public
 * address, which the network the tests run in may not reach; those of its store are left as they are.
 */
export function reachable(page: Page, link: string): string {
  const { pathname, search } = new URL(link);
  return pathname.startsWith("/api/") ? new URL(`${pathname}${search}`, page.url()).href : link;
}

/** The account signed in, with its campus and its own scope. */
export function self(page: Page): Promise<{ readonly id: string; readonly campus: string; readonly scope: string }> {
  return read(page, "/identity/me");
}

/**
 * Opens the first course of the catalogue that is not given in a language of its own, or the first one when all are, and
 * answers its id once it is whole. The pages of a course given in a language speak it, whatever the one of who reads them.
 */
export async function firstCourse(page: Page): Promise<string> {
  const { campus } = await self(page);
  const { items } = await read<{ readonly items: readonly { readonly id: string; readonly language_code: string | null }[] }>(page, `/courses/campuses/${campus}/catalogue`);
  const course = items.find((one) => !one.language_code) ?? items[0];
  expect(course, "the campus has a course").toBeDefined();
  await page.goto(`/courses/${course!.id}`);
  // Whole, so whatever looks at once for what the person may do there does not take what is still to come for missing.
  await page.waitForLoadState("networkidle");
  return course!.id;
}

/**
 * A way into a course for the learners of a test; its id. It goes with the people who came in by it when the test ends.
 */
export async function wayInto(page: Page, undo: (what: () => Promise<unknown>) => void, course: string, way: Readonly<Record<string, unknown>>): Promise<string> {
  const { scope } = await read<{ readonly scope: string }>(page, `/courses/courses/${course}`);
  const learner = (await read<readonly { readonly id: string; readonly template: string }[]>(page, `/access/scopes/${scope}/roles`)).find((role) => role.template === "learner");
  const { id } = await change<{ readonly id: string }>(page, "POST", `/enrol/courses/${course}/enrolment-instances`, { method: "manual", role: learner!.id, ...way });
  undo(() => remove(page, `/enrol/enrolment-instances/${id}`));
  return id;
}

/** Enrols people by a way into a course, as whoever manages its participants. */
export async function enrol(page: Page, way: string, accounts: readonly string[]): Promise<void> {
  await change(page, "POST", `/enrol/enrolment-instances/${way}/enrolments`, { accounts });
}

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
  "/my-courses",
  "/my-grades",
  "/courses",
  "/calendar",
  "/calendar?view=week",
  "/calendar?view=agenda",
  "/messages",
  "/admin/reports/users.absent",
  "/admin/reports/users.monthly",
  "/admin/reports/enrol.monthly",
  "/admin/reports/courses.storage",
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
  "/admin?tab=people",
  "/admin?tab=courses",
  "/admin?tab=system",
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
  "/admin/plugins",
  "/admin/plugins/widget_text",
  "/admin/plugins/publishers",
  "/admin/system/activity",
  "/admin/system/tasks",
  "/admin/system/schedules",
  "/admin/system/failures",
];

/** The pages of a course that whoever teaches it opens, in every tab. */
export function coursePages(course: string): readonly string[] {
  return ["/settings", "/settings?tab=settings", "/activities", "/calendar", "/permissions", "/permissions?tab=permissions", "/log", "/reports", "/reports/activities.visits", "/reports/activities.absent", "/reports/progress.participation", "/reports/progress.completion", "/bin", "/participants", "/participants?tab=methods", "/participants?tab=requests", "/participants?tab=groups", "/grades", "/grades?tab=setup", "/grades?tab=scales", "/grades?tab=exports", "/progress", "/progress?tab=criteria"].map((page) => `/courses/${course}${page}`);
}

/** `courseTab(page, "grades")`: a page of a course in its tabs, by its part of the address; the menu of the tabs holds those not in sight. */
export function courseTab(page: Page, place: string): Locator {
  return page.getByRole("navigation", { name: tAccount("course.pages") }).getByRole("link", { name: tAccount(`course.page.${place}`), exact: true });
}

/** `adminTab(page, "people")`: a tab of the administration; the menu of the tabs holds those not in sight. */
export function adminTab(page: Page, tab: string): Locator {
  return page.getByRole("navigation", { name: tAccount("admin.sections") }).getByRole("link", { name: tAccount(`admin.tab.${tab}`), exact: true });
}

/** The switch of the edit mode in the bar, for whoever may edit the page. */
export function editMode(page: Page): Locator {
  return page.getByRole("switch", { name: tAccount("editmode.label") });
}

/** Opens the menu of what may be done with an item, by its name, and chooses one: `act(row, "Unit 1", "builder.delete")`. */
export async function act(within: Page | Locator, name: string, action: string): Promise<void> {
  const page = "page" in within ? within.page() : within;
  await within.getByRole("button", { name: tAccount("builder.actions.of", { name }), exact: true }).last().click();
  await page.getByRole("menuitem", { name: tAccount(action), exact: true }).click();
}

/** Opens the menu of the tabs of the course shown, and answers it. */
export async function moreOfCourse(page: Page): Promise<Locator> {
  await page.getByRole("navigation", { name: tAccount("course.pages") }).getByRole("button").click();
  return page.getByRole("menu", { name: tAccount("nav.more") });
}

/**
 * The same page, whose `goto` and `reload` end once it holds one copy of its content. The server sends the content of
 * a page after its frame, in a hidden element, and for an instant it may be there beside the one the browser drew, so
 * whatever is looked for would be found twice.
 */
export function settling(page: Page): Page {
  const goto = page.goto.bind(page);
  const reload = page.reload.bind(page);
  const settled = async <T>(answer: T): Promise<T> => {
    await page.waitForFunction(() => !document.querySelector('div[hidden][id^="S:"]'));
    return answer;
  };
  page.goto = async (...asked) => settled(await goto(...asked));
  page.reload = async (...asked) => settled(await reload(...asked));
  return page;
}
