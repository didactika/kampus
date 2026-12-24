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

/** What the administration shows of what happens behind the campus: its log, its tasks, when they are done and what failed. */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { change, firstCourse, moreOfCourse, read, self, SOON, stamp, t } from "./support";

/** A task that repeats, as the server gives it. */
interface Repeating {
  readonly id: string;
  readonly type_code: string;
  readonly cron: string;
  readonly time_zone: string;
  readonly enabled: boolean;
  readonly version: number;
}

test("the log tells who did what, and keeps to what is asked of it in its address", async ({ page, undo }) => {
  const { campus } = await self(page);
  const { id } = await change<{ readonly id: string }>(page, "POST", `/customise/scopes/${campus}/fields`, { kind: "courses.course", type: "text", code: `e2e_${stamp()}`, name: "Room" });
  undo(() => change(page, "DELETE", `/customise/fields/${id}`));

  const entries = page.getByRole("list", { name: t("admin.log.title") }).getByRole("listitem");
  // The log is written a moment after the change, and the page tells what there was when it was read.
  await expect(async () => {
    await page.goto("/admin/system/activity");
    await expect(entries.filter({ hasText: t("customise.changed.event") }).first()).toBeVisible();
  }).toPass({ timeout: 30_000 });

  // What is written before the page answers is not kept: it is written again until it is.
  await expect(async () => {
    await page.getByRole("textbox", { name: t("admin.log.until"), exact: true }).fill("2001-01-01");
    await expect(page.getByText(t("admin.log.none.asked"))).toBeVisible({ timeout: 3_000 });
  }).toPass({ timeout: 30_000 });
  await expect(page).toHaveURL(/until=2001-01-01/);
  await page.reload();
  await expect(page.getByText(t("admin.log.none.asked"))).toBeVisible();
  await page.getByRole("button", { name: t("admin.log.clear") }).click();
  await expect(entries.first()).toBeVisible(SOON);
});

test("a role given to a person says to whom and which one, and is found by either of the two people", async ({ page, person }) => {
  const { campus } = await self(page);
  const learner = await person("Log");
  const role = (await read<readonly { readonly id: string; readonly short_name: string }[]>(page, `/access/scopes/${campus}/roles`)).find((one) => one.short_name === "campus_administrator")!;
  await change(page, "POST", `/access/scopes/${campus}/grants`, { principal: learner.id, role: role.id });

  await page.goto(`/admin/system/activity?person=${learner.id}&type=access.grant_created`);
  const entry = page.getByRole("list", { name: t("admin.log.title") }).getByRole("listitem").filter({ hasText: t("access.role.campus_administrator") });
  await expect(entry).toHaveCount(1, SOON);
  await expect(entry).toContainText(`${t("admin.log.about")} ${learner.name}`);
});

test("when a task is done is changed in the words of people, and it is done at once", async ({ page, undo }) => {
  const code = "files.sweep";
  const name = t(`${code}.job`);
  const now = async () => (await read<readonly Repeating[]>(page, "/tasks/schedules")).find((schedule) => schedule.type_code === code)!;
  const before = await now();
  undo(async () => {
    const { id, version } = await now();
    await change(page, "PATCH", `/tasks/schedules/${id}`, { cron: before.cron, time_zone: before.time_zone, enabled: before.enabled }, { "If-Match": `"${version}"` });
  });

  await page.goto("/admin/system/schedules");
  await page.getByRole("button", { name: t("admin.schedules.change.of", { name }) }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: t("admin.schedules.cadence") }).click();
  await page.getByRole("option", { name: t("admin.schedules.cadence.daily") }).click();
  await dialog.getByRole("textbox", { name: t("admin.schedules.time") }).fill("05:10");
  await dialog.getByRole("button", { name: t("admin.schedules.save") }).click();
  await expect(dialog).toBeHidden(SOON);
  const row = page.getByRole("list", { name: t("admin.schedules.title") }).getByRole("listitem").filter({ hasText: name });
  await expect(row).toContainText(t("admin.schedules.often.daily", { time: "05:10" }), SOON);
  expect((await now()).cron).toBe("10 5 * * *");

  await page.getByRole("button", { name: t("admin.schedules.run.of", { name }) }).click();
  await expect(page.getByText(t("admin.schedules.running"))).toBeVisible(SOON);
  await page.goto(`/admin/system/tasks?type=${code}`);
  const tasks = page.getByRole("list", { name: t("admin.tasks.title") }).getByRole("listitem");
  await expect(tasks.filter({ hasText: name }).first()).toBeVisible();
  await page.getByRole("button", { name: t("admin.tasks.open.of", { name }) }).first().click();
  await expect(page.getByRole("dialog", { name })).toBeVisible();
});

test("a rule nobody can follow is refused beside the field, and changes nothing", async ({ page }) => {
  // Not the task of the test before: they run at once, and each would find the one of the other changed.
  const code = "tasks.purge";
  const name = t(`${code}.job`);
  const rule = async () => (await read<readonly Repeating[]>(page, "/tasks/schedules")).find((schedule) => schedule.type_code === code)!.cron;
  const before = await rule();
  await page.goto("/admin/system/schedules");
  await page.getByRole("button", { name: t("admin.schedules.change.of", { name }) }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: t("admin.schedules.cadence") }).click();
  await page.getByRole("option", { name: t("admin.schedules.cadence.custom") }).click();
  await dialog.getByRole("textbox", { name: t("admin.schedules.rule") }).fill("every day");
  await dialog.getByRole("button", { name: t("admin.schedules.save") }).click();
  await expect(dialog.getByText(t("field.rule.cron"))).toBeVisible(SOON);
  await expect(dialog).toBeVisible();
  expect(await rule()).toBe(before);
});

test("what could not be done is listed, or said that nothing failed", async ({ page }) => {
  const { items } = await read<{ readonly items: readonly unknown[] }>(page, "/events/deliveries");
  await page.goto("/admin/system/failures");
  const list = page.getByRole("list", { name: t("admin.failures.title") });
  if (items.length) await expect(list.getByRole("button").first()).toBeEnabled();
  else await expect(page.getByText(t("admin.failures.none"))).toBeVisible();
  await expect(page.getByRole("button", { name: t("admin.failures.retry.all") })).toBeEnabled({ enabled: items.length > 0 });
});

test("the log of a course is in the menu of its tabs", async ({ page }) => {
  await firstCourse(page);
  await (await moreOfCourse(page)).getByRole("menuitem", { name: t("course.page.log") }).click();
  await expect(page.getByRole("heading", { name: t("admin.log.title"), exact: true })).toBeVisible(SOON);
});
