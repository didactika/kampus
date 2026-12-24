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
 * The roles of a campus as whoever manages them works with them: one is made from a template, changed, compared with
 * its template, given for a time and deleted; and what somebody else changed meanwhile is never written over.
 */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { act, change, expectAccessible, read, remove, self, SOON, stamp, tAccount as t } from "./support";

/** A role as the API lists it. */
interface Role {
  readonly id: string;
  readonly short_name: string;
  readonly version: number;
}

/** A role made for the test from the template of teachers; it goes when the test ends. */
async function made(page: Page, undo: (what: () => Promise<unknown>) => void, name: string): Promise<Role> {
  const { campus } = await self(page);
  const role = await change<Role>(page, "POST", `/access/scopes/${campus}/roles`, { short_name: name, template: "teacher", kinds: ["category", "course"] });
  undo(() => remove(page, `/access/roles/${role.id}`));
  return role;
}

test("a role is made from a template, changed all at once, taken back to its template and deleted", async ({ page, undo }) => {
  const name = `Tutor ${stamp()}`;
  undo(async () => {
    const { campus } = await self(page);
    for (const role of await read<readonly Role[]>(page, `/access/scopes/${campus}/roles`)) if (role.short_name.startsWith(name)) await remove(page, `/access/roles/${role.id}`);
  });
  await page.goto("/admin/roles");
  await page.getByRole("button", { name: t("admin.roles.new") }).click();
  const form = page.getByRole("dialog", { name: t("admin.roles.new") });
  await expect(form.getByRole("button", { name: t("admin.roles.create") })).toBeDisabled();
  await form.getByRole("textbox", { name: t("admin.roles.name") }).fill(name);
  await expectAccessible(page);
  await form.getByRole("button", { name: t("admin.roles.create") }).click();
  await expect(page.getByRole("heading", { level: 1, name })).toBeVisible(SOON);
  await expectAccessible(page);

  await page.getByRole("textbox", { name: t("admin.roles.name") }).fill(`${name} B`);
  await page.getByLabel(t("admin.roles.search")).fill(t("access.review.permission"));
  await page.getByRole("group", { name: t("access.review.permission") }).getByRole("button", { name: t("access.value.forbid") }).click();
  await expect(page.getByText(t("admin.changes", { n: 2 }))).toBeVisible();
  await page.getByRole("button", { name: t("admin.roles.save") }).click();
  await expect(page.getByText(t("admin.roles.saved.all"))).toBeVisible(SOON);
  await expect(page.getByRole("heading", { level: 1, name: `${name} B` })).toBeVisible(SOON);

  await page.getByRole("button", { name: t("admin.roles.compare") }).click();
  const comparison = page.getByRole("dialog");
  await expect(comparison.getByRole("list", { name: t("admin.roles.compare") }).getByText(t("access.review.permission"))).toBeVisible(SOON);
  await expectAccessible(page);
  await comparison.getByRole("button", { name: t("admin.roles.reset") }).click();
  await expect(page.getByText(t("admin.roles.reset.done"))).toBeVisible(SOON);

  await page.getByRole("button", { name: t("admin.roles.delete") }).click();
  await page.getByRole("dialog").getByRole("button", { name: t("admin.roles.delete") }).click();
  await expect(page).toHaveURL(/\/admin\/roles$/, SOON);
  await expect(page.getByRole("link", { name: `${name} B` })).toHaveCount(0);
});

test("what somebody else changed of a role meanwhile is shown before anything is saved over it", async ({ page, undo }) => {
  const role = await made(page, undo, `Tutor ${stamp()}`);
  await page.goto(`/admin/roles/${role.id}`);
  await page.getByLabel(t("admin.roles.search")).fill(t("access.review.permission"));
  await page.getByRole("group", { name: t("access.review.permission") }).getByRole("button", { name: t("access.value.deny") }).click();
  const renamed = `Tutor ${stamp()}`;
  await change(page, "PATCH", `/access/roles/${role.id}`, { short_name: renamed }, { "If-Match": `"${role.version}"` });
  await page.getByRole("button", { name: t("admin.roles.save") }).click();
  await expect(page.getByText(t("admin.roles.conflict"))).toBeVisible(SOON);
  await expect(page.getByRole("heading", { level: 1, name: renamed })).toBeVisible(SOON);
  await page.getByRole("button", { name: t("admin.roles.save") }).click();
  await expect(page.getByText(t("admin.roles.saved.all"))).toBeVisible(SOON);
});

test("a role given for a time ends when it says, and one somebody holds is not deleted", async ({ page, undo, person }) => {
  const role = await made(page, undo, `Tutor ${stamp()}`);
  const { campus } = await self(page);
  const [category] = await read<readonly { readonly id: string; readonly scope: string }[]>(page, `/courses/campuses/${campus}/categories`);
  test.skip(!category, "the campus has no category to give a role in");
  const ana = await person("Ana");
  const { id: grant } = await change<{ readonly id: string }>(page, "POST", `/access/scopes/${category!.scope}/grants`, { role: role.id, principal: ana.id });
  undo(() => page.request.delete(`/api/v1/access/grants/${grant}`, { headers: { "X-Kampus": "1" } }));

  await page.goto(`/admin/courses/categories/${category!.id}?tab=roles`);
  const found = page.getByRole("button", { name: new RegExp(ana.email) }).first();
  await expect(async () => {
    await page.getByRole("searchbox", { name: t("admin.account.search") }).fill("");
    await page.getByRole("searchbox", { name: t("admin.account.search") }).fill(ana.email);
    await expect(found).toBeVisible({ timeout: 5_000 });
  }).toPass(SOON);
  await found.click();
  await page.getByRole("combobox", { name: t("admin.scope.grants.role") }).click();
  await page.getByRole("option", { name: role.short_name }).click();
  await page.getByLabel(t("admin.scope.grants.until")).fill("2099-06-30T18:00");
  await page.getByRole("button", { name: t("admin.scope.grants.do") }).click();
  await expect(page.getByText(t("admin.scope.grants.given"))).toBeVisible(SOON);
  const grants = await read<readonly { readonly id: string; readonly principal: string; readonly valid_until: string | null }[]>(page, `/access/scopes/${category!.scope}/grants?role=${role.id}`);
  expect(grants.map((one) => one.id), "it is the grant there was, with its end").toEqual([grant]);
  expect(grants[0]!.valid_until).toContain("2099-06-30");

  await page.goto(`/admin/roles/${role.id}`);
  await page.getByRole("button", { name: t("admin.roles.delete") }).click();
  await page.getByRole("dialog").getByRole("button", { name: t("admin.roles.delete") }).click();
  await expect(page.getByText(t("admin.roles.delete.held"))).toBeVisible(SOON);
});

test("what a role may do is changed in one activity from the editor of its course, and follows the role again", async ({ page, undo }) => {
  const { campus } = await self(page);
  const [category] = await read<readonly { readonly id: string }[]>(page, `/courses/campuses/${campus}/categories`);
  test.skip(!category, "the campus has no category to make a course in");
  const word = stamp();
  type Course = { readonly id: string; readonly version: number };
  const course = await change<Course>(page, "POST", `/courses/categories/${category!.id}/courses`, { short_name: `E2E-${word}`, full_name: `E2E course ${word}` });
  undo(async () => {
    const { version } = await read<Course>(page, `/courses/courses/${course.id}`);
    await change(page, "PUT", `/courses/courses/${course.id}/state`, { to: "deletion_scheduled" }, { "If-Match": `"${version}"` });
  });
  const section = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${course.id}/sections`, { title: `Practice ${word}` });
  const activity = await change<{ readonly id: string; readonly scope: string }>(page, "POST", `/activities/sections/${section.id}/course-modules`, { type: "activities.page", title: `Workshop ${word}`, settings: {} });
  const changed = () => read<readonly { readonly permission: string; readonly value: string }[]>(page, `/access/scopes/${activity.scope}/overrides`);

  await page.goto(`/courses/${course.id}/content`);
  await expect(page, "the address the editor had opens the course in the edit mode").toHaveURL(new RegExp(`/courses/${course.id}$`));
  await act(page, `Workshop ${word}`, "builder.permissions");
  await expect(page).toHaveURL(new RegExp(`/activities/${activity.id}/permissions$`), SOON);
  await expect(page.getByRole("heading", { level: 1, name: `Workshop ${word}`, exact: true })).toBeVisible();
  await page.getByRole("button", { name: t("admin.scope.overrides.add"), exact: true }).click();
  const dialog = page.getByRole("dialog", { name: t("admin.scope.overrides.add"), exact: true });
  await dialog.getByRole("combobox", { name: t("admin.scope.grants.role"), exact: true }).click();
  await page.getByRole("option", { name: t("access.role.learner"), exact: true }).click();
  await dialog.getByRole("combobox", { name: t("admin.scope.overrides.permission"), exact: true }).click();
  await expect(page.getByRole("option", { name: t("access.role.manage.permission"), exact: true }), "what means nothing in an activity is not offered").toHaveCount(0);
  await page.getByRole("option", { name: t("activities.conditions.ignore.permission"), exact: true }).click();
  await dialog.getByRole("button", { name: t("admin.scope.overrides.add"), exact: true }).click();
  await expect(page.getByText(t("admin.scope.overrides.added"))).toBeVisible(SOON);
  expect(await changed()).toMatchObject([{ permission: "activities.conditions.ignore", value: "allow" }]);
  await expectAccessible(page);

  const row = page.getByRole("list", { name: t("admin.scope.overrides.title"), exact: true }).getByRole("listitem");
  await row.getByRole("button", { name: t("admin.scope.overrides.remove"), exact: true }).click();
  await expect(page.getByText(t("admin.scope.overrides.none"))).toBeVisible(SOON);
  expect(await changed()).toEqual([]);

  await page.goto(`/courses/${course.id}/content/permissions/${section.id}`);
  await expect(page, "the address they had leads to the one they have").toHaveURL(new RegExp(`/courses/${course.id}/sections/${section.id}/permissions$`));
  await expect(page.getByRole("main").getByText(`Practice ${word}`, { exact: true })).toBeVisible(SOON);
  await expect(page.getByRole("button", { name: t("admin.scope.overrides.add"), exact: true })).toBeVisible();
});
