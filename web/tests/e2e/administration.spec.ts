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
 * What whoever runs a campus does from its administration: suspend an account and bring it back, define a field, write
 * a rule, take the customisation to another campus in a package, and find the help of the page they are in.
 */

import { expect } from "@playwright/test";
import fs from "node:fs";

import { test } from "./fixtures";
import { enter, freshPage, signIn } from "./people";
import { adminTab, change, firstCourse, read, remove, self, SOON, stamp, t as inEnglish, tAccount as t } from "./support";

test("the administration has a tab for each area, and a page inside says its tab and its group, with the search at hand", async ({ page }) => {
  await page.goto("/admin");
  await expect(adminTab(page, "general")).toHaveAttribute("aria-current", "page");
  await adminTab(page, "people").click();
  await expect(page).toHaveURL(/\/admin\?tab=people$/);
  const group = page.getByRole("region", { name: t("admin.area.accounts"), exact: true });
  await group.getByRole("link", { name: t("admin.page.groups") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.groups") })).toBeVisible();
  await expect(adminTab(page, "people")).toHaveAttribute("aria-current", "page");
  const trail = page.getByRole("navigation", { name: t("admin.trail") });
  await expect(trail.getByRole("link")).toHaveText([t("admin.tab.people"), t("admin.area.accounts")]);

  const search = page.getByRole("searchbox", { name: t("admin.search.all") });
  const found = page.getByRole("list", { name: t("admin.search.results") });
  await search.fill(t("admin.page.log"));
  await expect(found.getByRole("link")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(found).toBeHidden();
  await expect(search).toBeFocused();
  await search.click();
  await expect(found.getByRole("link"), "the field opens again what it had found").toHaveCount(1);
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/admin\/system\/activity$/);
  await expect(adminTab(page, "reports")).toHaveAttribute("aria-current", "page");
  await expect(found).toBeHidden();
  await search.fill("zzzz");
  await expect(page.getByRole("status").filter({ hasText: t("admin.search.none", { q: "zzzz" }) })).toBeVisible();

  await trail.getByRole("link", { name: t("admin.tab.reports"), exact: true }).click();
  await expect(page).toHaveURL(/\/admin\?tab=reports$/);
  await page.goto("/admin?tab=nothing");
  await expect(adminTab(page, "general"), "a tab that does not exist opens the first").toHaveAttribute("aria-current", "page");
});

test("an account is suspended, which closes its sessions and its door, and brought back", async ({ page, person, browser }) => {
  const somebody = await person("Olga");
  const status = async () => (await read<{ readonly status: string }>(page, `/identity/accounts/${somebody.id}`)).status;
  await page.goto(`/admin/people/${somebody.id}`);
  await page.getByRole("button", { name: t("admin.people.to.suspended") }).click();
  await page.getByRole("dialog", { name: t("admin.people.confirm.suspended", { name: somebody.name }) }).getByRole("button", { name: t("admin.people.to.suspended") }).click();
  await expect.poll(status, SOON).toBe("suspended");
  await somebody.page.goto("/courses");
  await expect(somebody.page).toHaveURL(/\/sign-in/, SOON);
  const trying = await freshPage(browser);
  await enter(trying, somebody.email, somebody.password);
  await expect(trying.getByText(inEnglish("signin.failed"))).toBeVisible(SOON);

  await page.getByRole("button", { name: t("admin.people.to.active") }).click();
  await expect.poll(status, SOON).toBe("active");
  await signIn(trying, somebody.email, somebody.password);
  await trying.context().close();
});

test("a field is defined for the courses of the campus and removed", async ({ page, undo }) => {
  const { campus } = await self(page);
  const name = `E2E field ${stamp()}`;
  const fields = async () => (await read<readonly { readonly id: string; readonly name: string; readonly type: string }[]>(page, `/customise/scopes/${campus}/fields?kind=courses.course`)).filter((field) => field.name === name);
  undo(async () => {
    for (const field of await fields()) await change(page, "DELETE", `/customise/fields/${field.id}`);
  });
  await page.goto("/admin/appearance/fields");
  await page.getByRole("button", { name: t("admin.fields.add") }).click();
  const adding = page.getByRole("dialog", { name: t("admin.fields.add") });
  await adding.getByRole("textbox", { name: t("admin.fields.name") }).fill(name);
  await adding.getByRole("combobox", { name: t("admin.fields.type") }).click();
  await page.getByRole("option", { name: t("admin.fields.type.choice"), exact: true }).click();
  await adding.getByRole("textbox", { name: t("admin.fields.choices") }).fill("Morning\nEvening");
  await adding.getByRole("button", { name: t("admin.fields.add") }).click();
  await expect(adding).toBeHidden(SOON);
  await expect.poll(async () => (await fields()).map((field) => field.type), SOON).toEqual(["choice"]);
  await page.getByRole("button", { name: t("admin.fields.remove.of", { name }) }).click();
  await page.getByRole("dialog", { name: t("admin.fields.remove.title", { name }) }).getByRole("button", { name: t("admin.fields.remove") }).click();
  await expect.poll(fields, SOON).toEqual([]);
});

test("a rule is written, switched off, its runs are read, and it is removed", async ({ page, undo }) => {
  const { campus } = await self(page);
  const name = `E2E rule ${stamp()}`;
  const course = await firstCourse(page);
  const { full_name: ofCourse } = await read<{ readonly full_name: string }>(page, `/courses/courses/${course}`);
  const group = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course}/groups`, { name });
  undo(() => remove(page, `/courses/groups/${group.id}`));
  const rules = async () => (await read<readonly { readonly id: string; readonly name: string; readonly enabled: boolean }[]>(page, `/customise/scopes/${campus}/rules`)).filter((rule) => rule.name === name);
  undo(async () => {
    for (const rule of await rules()) await change(page, "DELETE", `/customise/rules/${rule.id}`);
  });
  await page.goto("/admin/automation/rules");
  const add = page.getByRole("button", { name: t("admin.rules.add") });
  await expect(add).toBeVisible();
  test.skip(await add.isDisabled(), "no module offers an action");
  await add.click();
  const adding = page.getByRole("dialog", { name: t("admin.rules.add") });
  await adding.getByRole("textbox", { name: t("admin.rules.name") }).fill(name);
  const done = adding.getByRole("button", { name: t("admin.rules.add") });
  await expect(done, "an action is told everything it asks for").toBeDisabled();
  const inCourse = adding.getByRole("combobox", { name: t("admin.rules.course") });
  await inCourse.fill(ofCourse);
  await page.getByRole("option", { name: ofCourse }).first().click();
  await adding.getByRole("combobox", { name: t("admin.rules.group"), exact: true }).click();
  await page.getByRole("option", { name, exact: true }).click();
  await done.click();
  await expect(adding).toBeHidden(SOON);
  await expect.poll(async () => (await rules()).map((rule) => rule.enabled), SOON).toEqual([true]);
  await page.getByRole("switch", { name: t("admin.rules.enabled.of", { name }) }).click();
  await expect.poll(async () => (await rules()).map((rule) => rule.enabled), SOON).toEqual([false]);
  const row = page.getByRole("list", { name: t("admin.rules.list") }).getByRole("listitem").filter({ hasText: name });
  await row.getByRole("button", { name: t("admin.rules.runs") }).click();
  const runs = page.getByRole("dialog", { name: t("admin.rules.runs.of", { name }) });
  await expect(runs.getByText(t("admin.rules.runs.none"))).toBeVisible(SOON);
  await runs.getByRole("button", { name: t("action.close") }).click();
  await row.getByRole("button", { name: t("admin.rules.remove") }).click();
  await page.getByRole("dialog", { name: t("admin.rules.remove.title", { name }) }).getByRole("button", { name: t("admin.rules.remove") }).click();
  await expect.poll(rules, SOON).toEqual([]);
});

test("the customisation is exported, a package with mistakes is refused telling each of them, and one without them is applied without what the site does not have", async ({ page, undo }) => {
  const { campus } = await self(page);
  const code = `e2e_${stamp()}`;
  const fields = async () => (await read<readonly { readonly id: string; readonly code: string }[]>(page, `/customise/scopes/${campus}/fields?kind=courses.course`)).filter((field) => field.code === code);
  undo(async () => {
    for (const field of await fields()) await change(page, "DELETE", `/customise/fields/${field.id}`);
  });
  await page.goto("/admin/automation/packages");
  const taken = page.waitForEvent("download");
  await page.getByRole("button", { name: t("admin.packages.export.do") }).click();
  const exported = JSON.parse(fs.readFileSync(await (await taken).path(), "utf8")) as { readonly format: number };

  const bring = (content: unknown) => page.locator('input[type="file"]').setInputFiles({ name: "package.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(content)) });
  const field = { kind: "courses.course", type: "text", code, name: "Room" };
  const problems = page.getByRole("list", { name: t("admin.packages.refused") });
  // What appears twice is told first; what does not fit the campus, once the package holds together.
  await bring({ format: exported.format, fields: [field, field] });
  await expect(problems.getByRole("listitem").filter({ hasText: "Room" })).toContainText(t("admin.packages.rule.unique"), SOON);
  await bring({ format: exported.format, fields: [{ ...field, type: "choice" }], theme: { tokens: { radius: "900" }, locked: false } });
  await expect(problems.getByRole("listitem")).toHaveCount(2, SOON);
  await expect(problems.getByRole("listitem").filter({ hasText: "Room" })).toContainText(t("admin.packages.rule.type"));
  expect(await fields(), "a package with mistakes brings nothing").toEqual([]);

  await bring({ format: exported.format, fields: [field], terms: [{ code: "e2e.nothing", language: "en", singular: "Thing", plural: "Things" }] });
  await expect(page.getByRole("list", { name: t("admin.packages.import") }).getByRole("listitem")).toContainText(code, SOON);
  await expect(page.getByRole("list", { name: t("admin.packages.left_out.list") }).getByRole("listitem")).toContainText("e2e.nothing");
  await expect(problems).toBeHidden();
  await page.getByRole("button", { name: t("admin.packages.apply") }).click();
  await expect.poll(async () => (await fields()).length, SOON).toBe(1);
});

test("the help of the bar leads to the page of the handbook about what is on the screen", async ({ page }) => {
  const help = page.getByRole("banner").getByRole("link", { name: t("nav.help") });
  await page.goto("/courses");
  test.skip(!(await help.isVisible()), "the campus has no handbook");
  const ofCourses = await help.getAttribute("href");
  await page.goto("/account");
  await expect(help).not.toHaveAttribute("href", ofCourses!);
  await expect(help).toHaveAttribute("href", /^https?:\/\/.+\/$/);
});
