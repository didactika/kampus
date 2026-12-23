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

/** A course grades with a scale of its own: the scale is added, a record uses it and a grade is one of its items. */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { change, enrol, firstCourse, read, remove, self, SOON, stamp, tAccount as t, wayInto } from "./support";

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
