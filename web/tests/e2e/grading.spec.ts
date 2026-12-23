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

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { change, enrol, expectAccessible, firstCourse, read, remove, self, SOON, stamp, tAccount as t, wayInto } from "./support";

test("a scale is added to a course, a record grades with it, and a grade is chosen, shown and taken away", async ({ page, undo }) => {
  test.setTimeout(120_000);
  const me = await self(page);
  const course = await firstCourse(page);
  test.skip(!(await page.getByRole("link", { name: t("grades.open") }).isVisible()), "the account does not grade this course");
  const { scope } = await read<{ readonly scope: string }>(page, `/courses/courses/${course}`);
  const name = `E2E scale ${stamp()}`;
  type Item = { readonly id: string; readonly title: string };
  type Scale = { readonly code: string; readonly name: string };
  const records = async () => (await read<{ readonly records: readonly Item[] }>(page, `/records/courses/${course}/records`)).records.filter((record) => record.title === name);
  const scales = async () => (await read<readonly Scale[]>(page, `/records/scopes/${scope}/scales`)).filter((scale) => scale.name === name);
  const way = await wayInto(page, undo, course, { name });
  await enrol(page, way, [me.id]);
  undo(async () => {
    for (const record of await records()) await remove(page, `/records/records/${record.id}`);
    for (const scale of await scales()) await change(page, "DELETE", `/records/scopes/${scope}/scales/${scale.code}`);
    expect([...(await records()), ...(await scales())], "what the test made is taken away").toEqual([]);
  });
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
});

test("a category with records is deleted once they have moved to the one above, and never while something cannot move", async ({ page, undo }) => {
  test.setTimeout(120_000);
  const course = await firstCourse(page);
  test.skip(!(await page.getByRole("link", { name: t("grades.open") }).isVisible()), "the account does not grade this course");
  const made = stamp();
  type Tree = { readonly categories: readonly { readonly id: string; readonly name: string; readonly parent: string | null }[]; readonly records: readonly { readonly id: string; readonly title: string; readonly category: string | null; readonly kind: string }[] };
  const mine = async () => {
    const { categories, records } = await read<Tree>(page, `/records/courses/${course}/records`);
    return { categories: categories.filter((c) => c.name.endsWith(made)), records: records.filter((r) => r.title.endsWith(made) && r.kind === "manual") };
  };
  undo(async () => {
    const left = await mine();
    for (const { id } of left.records) {
      await change(page, "DELETE", `/records/records/${id}/lock`);
      await remove(page, `/records/records/${id}`);
    }
    const inside = left.categories.filter((c) => left.categories.some((other) => other.id === c.parent));
    for (const { id } of [...inside, ...left.categories.filter((c) => !inside.includes(c))]) await change(page, "DELETE", `/records/record-categories/${id}`);
    expect(await mine(), "what the test made is taken away").toEqual({ categories: [], records: [] });
  });
  const add = async (path: string, data: object) => (await change<{ readonly id: string }>(page, "POST", `/records/courses/${course}/records/${path}`, data)).id;
  const category = (name: string, parent: string | null) => add("categories", { name: `${name} ${made}`, method: "natural", parent, drop_lowest: 0, keep_highest: 0, exclude_empty: true, place: { at: "last" } });
  const record = (name: string, within: string) => add("items", { title: `${name} ${made}`, category: within, grade_type: "value", min: "0", max: "10" });
  /** The dialog that asks before a category is deleted. */
  const asking = async (name: string) => {
    await page.goto(`/courses/${course}/grades?tab=setup`, SOON);
    await page.getByRole("list", { name: t("grades.setup.categories") }).getByRole("listitem").filter({ hasText: `${name} ${made}` }).first().getByRole("button", { name: t("grades.setup.delete") }).click(SOON);
    return page.getByRole("dialog", { name: t("grades.setup.delete.title", { name: `${name} ${made}` }) });
  };
  const outer = await category("Outer", null);
  const inner = await category("Inner", outer);
  const first = await record("First", inner);
  await record("Second", inner);

  const held = await asking("Outer");
  await expect(held.getByText(t("grades.setup.delete.category.within", { names: `Inner ${made}` }))).toBeVisible();
  await expect(held.getByRole("button", { name: t("grades.setup.delete") })).toBeDisabled();
  await expectAccessible(page);

  await change(page, "PUT", `/records/records/${first}/lock`);
  const locked = await asking("Inner");
  await expect(locked.getByText(t("grades.setup.delete.category.locked", { names: `First ${made}` }))).toBeVisible();
  await change(page, "DELETE", `/records/records/${first}/lock`);

  const moving = await asking("Inner");
  await expect(moving.getByText(t("grades.setup.delete.category.moving", { n: 2, name: `Outer ${made}` }))).toBeVisible();
  await moving.getByRole("button", { name: t("grades.setup.delete.category.move") }).click(SOON);
  await expect(moving).toBeHidden(SOON);
  const now = await mine();
  expect(now.categories.map((c) => c.id), "only the category deleted goes").toEqual([outer]);
  expect(now.records.map((r) => [r.title, r.category]), "its records keep their order in the category above").toEqual([[`First ${made}`, outer], [`Second ${made}`, outer]]);
});
