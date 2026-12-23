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
 * How a course grades: with a scale of its own, which a record uses and a grade is one of its items; and in categories,
 * one of which is deleted without losing what it holds.
 */

import { expect, type Page, test } from "@playwright/test";

import { expectAccessible, tAccount as t } from "./support";

const SOON = { timeout: 12_000 };
const CHANGE = { "X-Kampus": "1" };

/** Reads something of the API as the person signed in. */
async function read<T>(page: Page, path: string): Promise<T> {
  return (await (await page.request.get(`/api/v1${path}`)).json()) as T;
}

/** Deletes something at the version it is at now. */
async function remove(page: Page, path: string): Promise<void> {
  const { version } = await read<{ readonly version: number }>(page, path);
  await page.request.delete(`/api/v1${path}`, { headers: { ...CHANGE, "If-Match": `"${version}"` } });
}

test("a scale is added to a course, a record grades with it, and a grade is chosen, shown and taken away", async ({ page }) => {
  test.setTimeout(120_000);
  const me = await read<{ readonly id: string; readonly campus: string }>(page, "/identity/me");
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  test.skip(!(await page.getByRole("link", { name: t("grades.open") }).isVisible()), "the account does not grade this course");
  const course = page.url().split("/courses/")[1]!;
  const { scope } = await read<{ readonly scope: string }>(page, `/courses/courses/${course}`);
  const name = `E2E scale ${Date.now().toString(36)}`;
  type Item = { readonly id: string; readonly title: string };
  type Scale = { readonly code: string; readonly name: string };
  const records = async () => (await read<{ readonly records: readonly Item[] }>(page, `/records/courses/${course}/records`)).records.filter((record) => record.title === name);
  const scales = async () => (await read<readonly Scale[]>(page, `/records/scopes/${scope}/scales`)).filter((scale) => scale.name === name);
  const role = (await read<readonly { readonly id: string; readonly short_name: string }[]>(page, `/access/scopes/${me.campus}/roles`)).find((r) => r.short_name === "learner")!;
  const way = (await (await page.request.post(`/api/v1/enrol/courses/${course}/enrolment-instances`, { headers: CHANGE, data: { method: "manual", name, role: role.id } })).json()) as { readonly id: string };
  await page.request.post(`/api/v1/enrol/enrolment-instances/${way.id}/enrolments`, { headers: CHANGE, data: { accounts: [me.id] } });
  try {
    await page.goto(`/courses/${course}/grades?tab=scales`, SOON);
    await page.getByRole("button", { name: t("grades.scales.add") }).click(SOON);
    const adding = page.getByRole("dialog", { name: t("grades.scales.add") });
    await adding.getByRole("textbox", { name: t("grades.setup.name") }).fill(name, SOON);
    await adding.getByRole("textbox", { name: t("grades.scales.items") }).fill("Poor\nGood\nGreat", SOON);
    await adding.getByRole("button", { name: t("participants.save") }).click(SOON);
    await expect(adding).toBeHidden(SOON);
    await expect(page.getByText("Poor · Good · Great").first()).toBeVisible(SOON);

    await page.goto(`/courses/${course}/grades?tab=setup`, SOON);
    await page.getByRole("button", { name: t("grades.setup.record.add") }).click(SOON);
    const record = page.getByRole("dialog", { name: t("grades.setup.record.add") });
    await record.getByRole("textbox", { name: t("grades.setup.title") }).fill(name, SOON);
    await record.getByRole("combobox", { name: t("grades.setup.type") }).click(SOON);
    await page.getByRole("option", { name: t("grades.type.scale") }).click(SOON);
    await record.getByRole("combobox", { name: t("grades.type.scale") }).click(SOON);
    await page.getByRole("option", { name }).click(SOON);
    await record.getByRole("button", { name: t("participants.save") }).click(SOON);
    await expect(record).toBeHidden(SOON);

    await page.goto(`/courses/${course}/grades`, SOON);
    const cell = page.getByRole("button", { name: new RegExp(`^${t("grades.cell.edit", { name: "NAME", record: name }).replace("NAME", ".+")}$`) }).first();
    await cell.click(SOON);
    const choice = page.getByRole("combobox", { name: new RegExp(name) });
    await choice.selectOption({ label: "Good" }, SOON);
    await choice.press("Enter");
    await expect(cell).toHaveText("Good", SOON);
    await cell.click(SOON);
    await choice.selectOption({ index: 0 }, SOON);
    await choice.press("Enter");
    await expect(cell).toHaveText("–", SOON);
  } finally {
    for (const record of await records()) await remove(page, `/records/records/${record.id}`);
    for (const scale of await scales()) await page.request.delete(`/api/v1/records/scopes/${scope}/scales/${scale.code}`, { headers: CHANGE });
    await remove(page, `/enrol/enrolment-instances/${way.id}`);
  }
  expect([...(await records()), ...(await scales())], "what the test made is taken away").toEqual([]);
});

test("a category with records is deleted once they have moved to the one above, and never while something cannot move", async ({ page }) => {
  test.setTimeout(120_000);
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  test.skip(!(await page.getByRole("link", { name: t("grades.open") }).isVisible()), "the account does not grade this course");
  const course = page.url().split("/courses/")[1]!;
  const stamp = Date.now().toString(36);
  type Tree = { readonly categories: readonly { readonly id: string; readonly name: string; readonly parent: string | null }[]; readonly records: readonly { readonly id: string; readonly title: string; readonly category: string | null; readonly kind: string }[] };
  const tree = () => read<Tree>(page, `/records/courses/${course}/records`);
  const mine = async () => {
    const { categories, records } = await tree();
    return { categories: categories.filter((c) => c.name.endsWith(stamp)), records: records.filter((r) => r.title.endsWith(stamp) && r.kind === "manual") };
  };
  const add = async (path: string, data: object) => {
    const made = await page.request.post(`/api/v1/records/courses/${course}/records/${path}`, { headers: CHANGE, data });
    expect(made.status(), await made.text()).toBe(201);
    return ((await made.json()) as { readonly id: string }).id;
  };
  const category = (name: string, parent: string | null) => add("categories", { name: `${name} ${stamp}`, method: "natural", parent, drop_lowest: 0, keep_highest: 0, exclude_empty: true, place: { at: "last" } });
  const record = (name: string, within: string) => add("items", { title: `${name} ${stamp}`, category: within, grade_type: "value", min: "0", max: "10" });
  /** The dialog that asks before a category is deleted. */
  const asking = async (name: string) => {
    await page.goto(`/courses/${course}/grades?tab=setup`, SOON);
    await page.getByRole("list", { name: t("grades.setup.categories") }).getByRole("listitem").filter({ hasText: `${name} ${stamp}` }).first().getByRole("button", { name: t("grades.setup.delete") }).click(SOON);
    return page.getByRole("dialog", { name: t("grades.setup.delete.title", { name: `${name} ${stamp}` }) });
  };
  try {
    const outer = await category("Outer", null);
    const inner = await category("Inner", outer);
    const first = await record("First", inner);
    await record("Second", inner);

    const held = await asking("Outer");
    await expect(held.getByText(t("grades.setup.delete.category.within", { names: `Inner ${stamp}` }))).toBeVisible();
    await expect(held.getByRole("button", { name: t("grades.setup.delete") })).toBeDisabled();
    await expectAccessible(page);

    await page.request.put(`/api/v1/records/records/${first}/lock`, { headers: CHANGE });
    const locked = await asking("Inner");
    await expect(locked.getByText(t("grades.setup.delete.category.locked", { names: `First ${stamp}` }))).toBeVisible();
    await page.request.delete(`/api/v1/records/records/${first}/lock`, { headers: CHANGE });

    const moving = await asking("Inner");
    await expect(moving.getByText(t("grades.setup.delete.category.moving", { n: 2, name: `Outer ${stamp}` }))).toBeVisible();
    await moving.getByRole("button", { name: t("grades.setup.delete.category.move") }).click(SOON);
    await expect(moving).toBeHidden(SOON);
    const now = await mine();
    expect(now.categories.map((c) => c.id), "only the category deleted goes").toEqual([outer]);
    expect(now.records.map((r) => [r.title, r.category]), "its records keep their order in the category above").toEqual([[`First ${stamp}`, outer], [`Second ${stamp}`, outer]]);
  } finally {
    const left = await mine();
    for (const { id } of left.records) {
      await page.request.delete(`/api/v1/records/records/${id}/lock`, { headers: CHANGE });
      await remove(page, `/records/records/${id}`);
    }
    const inside = left.categories.filter((c) => left.categories.some((other) => other.id === c.parent));
    for (const { id } of [...inside, ...left.categories.filter((c) => !inside.includes(c))]) await page.request.delete(`/api/v1/records/record-categories/${id}`, { headers: CHANGE });
  }
  expect(await mine(), "what the test made is taken away").toEqual({ categories: [], records: [] });
});
