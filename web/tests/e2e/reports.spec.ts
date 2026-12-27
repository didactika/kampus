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

/** The reports of the campus and of a course: where they are, what they are narrowed by and what is done with them. */

import { expect, test, type Page } from "@playwright/test";

import { adminTab, expectAccessible, firstCourse, moreOfCourse, read, self, SOON, tAccount as t } from "./support";

/** A report offered in a place. */
interface Offered {
  readonly reports: readonly { readonly code: string; readonly text: string }[];
}

/** The first course of the catalogue where a report has people. */
async function courseWithPeople(page: Page, report: string): Promise<string> {
  const { campus } = await self(page);
  const { items } = await read<{ readonly items: readonly { readonly id: string; readonly scope: string }[] }>(page, `/courses/campuses/${campus}/catalogue`);
  for (const { id, scope } of items) {
    const { rows } = await read<{ readonly rows: readonly unknown[] }>(page, `/reports/scopes/${scope}/reports/${report}`);
    if (rows.length) return id;
  }
  throw new Error("the campus has no course with people");
}

test("the reports of the campus are in the tab of the reports, each with its page", async ({ page }) => {
  const { campus } = await self(page);
  const { reports } = await read<Offered>(page, `/reports/scopes/${campus}/reports`);
  expect(reports.length).toBeGreaterThan(0);
  await page.goto("/admin");
  await adminTab(page, "reports").click();
  for (const { text } of reports) await expect(page.getByRole("link", { name: t(text) })).toBeVisible(SOON);
  await page.getByRole("link", { name: t("users.report.monthly") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("users.report.monthly") })).toBeVisible(SOON);
  const table = page.getByRole("table", { name: t("users.report.monthly") });
  await expect(table.getByRole("columnheader")).toHaveText([t("users.report.monthly.month"), t("users.report.monthly.made"), t("users.report.monthly.total")]);
  await expect(table.getByRole("rowheader").first()).toBeVisible();
  await expect(page.getByRole("button", { name: t("reports.export") })).toBeEnabled();
  await expectAccessible(page);
});

test("a report of a course waits for the activity it is about and keeps what it is asked in its address", async ({ page }) => {
  const course = await firstCourse(page);
  const [activity] = await read<readonly { readonly id: string; readonly title: string }[]>(page, `/activities/courses/${course}/course-modules`);
  await (await moreOfCourse(page)).getByRole("menuitem", { name: t("course.page.reports") }).click();
  await page.getByRole("link", { name: t("progress.report.participation") }).click();
  await expect(page.getByText(t("reports.activity.first"))).toBeVisible(SOON);
  await expect(page.getByRole("button", { name: t("reports.export") })).toBeDisabled();
  await page.goto(`/courses/${course}/reports/progress.participation?activity=${activity!.id}`);
  const table = page.getByRole("table", { name: t("progress.report.participation") });
  await expect(table.or(page.getByText(t("reports.none")))).toBeVisible(SOON);
  await page.getByRole("combobox", { name: t("reports.show") }).click();
  await page.getByRole("option", { name: t("progress.report.participation.show.missing") }).click();
  await expect(page).toHaveURL(/show=missing/);
  await expectAccessible(page);
});

test("whoever reads a report of people may write to them, and is told that they are not told why", async ({ page }) => {
  const course = await courseWithPeople(page, "progress.completion");
  await page.goto(`/courses/${course}/reports/progress.completion`);
  await page.getByRole("button", { name: t("reports.write") }).click();
  const dialog = page.getByRole("dialog", { name: t("reports.write") });
  const send = dialog.getByRole("button", { name: t("reports.write.send") });
  await expect(send).toBeDisabled();
  await dialog.getByRole("textbox", { name: t("reports.write.text") }).fill("Hello");
  await expect(send).toBeEnabled();
  await dialog.getByRole("button", { name: t("action.cancel") }).click();
  await expect(dialog).toBeHidden();
});

test("a report is sent each week or month to whoever may read it, changed and stopped", async ({ page }) => {
  const { campus } = await self(page);
  const [me] = await read<readonly { readonly account: string; readonly name: string }[]>(page, `/reports/scopes/${campus}/reports/users.absent/readers`);
  const name = me!.name || t("messages.unnamed");
  await page.goto("/admin/reports/users.absent");
  await page.getByRole("button", { name: t("reports.schedule"), exact: true }).click();
  const dialog = page.getByRole("dialog", { name: t("reports.schedule") });
  const arrange = dialog.getByRole("button", { name: t("reports.schedule.arrange") });
  await expect(arrange).toBeDisabled();
  await dialog.getByRole("list", { name: t("people.found") }).getByRole("button", { name, exact: true }).first().click(SOON);
  await expect(dialog.getByRole("group", { name: t("people.chosen") })).toContainText(name);
  await expectAccessible(page);
  await arrange.click();
  await expect(dialog).toBeHidden(SOON);
  const list = page.getByRole("list", { name: t("reports.schedules") });
  const row = list.getByRole("listitem").last();
  await expect(row).toContainText(t("reports.schedule.week"), SOON);
  await expect(row).toContainText(name);
  const rows = await list.getByRole("listitem").count();
  await row.getByRole("button", { name: t("reports.schedule.change") }).click();
  await dialog.getByRole("combobox", { name: t("reports.schedule.every") }).click();
  await page.getByRole("option", { name: t("reports.schedule.month"), exact: true }).click();
  await dialog.getByRole("button", { name: t("reports.schedule.save") }).click();
  await expect(dialog).toBeHidden(SOON);
  await expect(list.getByText(t("reports.schedule.month")).last()).toBeVisible(SOON);
  await list.getByRole("listitem").last().getByRole("button", { name: t("reports.schedule.stop") }).click();
  await page.getByRole("dialog", { name: t("reports.schedule.stop.title") }).getByRole("button", { name: t("reports.schedule.stop") }).click();
  await expect(rows > 1 ? list.getByRole("listitem") : list).toHaveCount(rows > 1 ? rows - 1 : 0, SOON);
});
