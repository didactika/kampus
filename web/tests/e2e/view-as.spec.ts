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
 * A teacher sees their course as a learner: from the course, from the row of a participant and until they leave it or
 * go somewhere else. Everything is done by people made for the test, each in their own browser, since what one browser
 * sees as another role is seen so in all of its tabs.
 */

import { expect, type Page } from "@playwright/test";

import type { CoursePage } from "../../src/api/types";

import { test } from "./fixtures";
import type { Somebody } from "./people";
import { change, courseTab, enrol, expectAccessible, moreOfCourse, read, SOON, stamp, t, wayInto } from "./support";

/** A course of the campus, open to its people. */
interface Course {
  readonly id: string;
  readonly scope: string;
  readonly full_name: string;
}

/** Gives somebody a role of the campus in a scope until the test ends. */
async function give(page: Page, undo: (what: () => Promise<unknown>) => void, somebody: Somebody, scope: string, template: string): Promise<void> {
  const roles = await read<readonly { readonly id: string; readonly template: string }[]>(page, `/access/scopes/${scope}/roles`);
  const { id } = await change<{ readonly id: string }>(page, "POST", `/access/scopes/${scope}/grants`, { role: roles.find((role) => role.template === template)!.id, principal: somebody.id });
  undo(() => change(page, "DELETE", `/access/grants/${id}`));
}

/** The first course of the catalogue. */
async function aCourse(page: Page): Promise<Course> {
  const { campus } = await read<{ readonly campus: string }>(page, "/identity/me");
  const { items } = await read<{ readonly items: readonly { readonly id: string }[] }>(page, `/courses/campuses/${campus}/catalogue?state=published`);
  return read<Course>(page, `/courses/courses/${items[0]!.id}`);
}

test("a teacher sees their course as a learner, changes nothing meanwhile, and leaves", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const course = await aCourse(page);
  const teacher = await person("Eva");
  await give(page, undo, teacher, course.scope, "teacher");
  const own = teacher.page;
  const bar = own.getByRole("region", { name: t("viewas.bar") });
  const edit = own.getByRole("link", { name: t("builder.open") });

  await test.step("it starts at the course, as a learner unless another role is chosen", async () => {
    await own.goto(`/courses/${course.id}`);
    await expect(edit).toBeVisible(SOON);
    await expect(bar).toHaveCount(0);
    await (await moreOfCourse(own)).getByRole("menuitem", { name: t("viewas.action"), exact: true }).click();
    const dialog = own.getByRole("dialog", { name: t("viewas.title", { place: course.full_name }) });
    await expect(dialog.getByRole("combobox", { name: t("viewas.role") })).toHaveText(t("access.role.learner"), SOON);
    await expectAccessible(own);
    await dialog.getByRole("button", { name: t("viewas.start"), exact: true }).click();
    await expect(bar).toContainText(t("viewas.as", { place: course.full_name, role: t("access.role.learner") }), SOON);
    await expect(own.getByRole("heading", { level: 1, name: course.full_name })).toBeVisible();
    await expect(edit).toHaveCount(0);
    await expect(courseTab(own, "participants")).toHaveCount(0);
    await expectAccessible(own);
  });

  await test.step("nothing changes, whatever is asked", async () => {
    const refused = await own.request.post(`/api/v1/courses/courses/${course.id}/sections`, { headers: { "X-Kampus": "1" }, data: { title: "Unit", place: { at: "first" } } });
    expect(refused.status()).toBe(403);
    expect((await refused.json()) as object).toMatchObject({ code: "access.view_as_read_only" });
  });

  await test.step("the bar goes with the person through the course and stays after reading it again", async () => {
    const activity = own.locator(`a[href^="/courses/${course.id}/activities/"]`).first();
    if (await activity.count()) {
      await activity.click();
      await expect(own).toHaveURL(/\/activities\//, SOON);
      await expect(own.getByRole("heading", { level: 1 })).toBeVisible(SOON);
    }
    await own.reload();
    await expect(bar).toBeVisible(SOON);
    await own.setViewportSize({ width: 320, height: 640 });
    expect(await own.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), "it fits a phone").toBe(true);
    await own.setViewportSize({ width: 1280, height: 720 });
  });

  await test.step("leaving gives the person their own roles back", async () => {
    await bar.getByRole("button", { name: t("viewas.leave") }).click();
    await expect(own.getByText(t("viewas.left"))).toBeVisible(SOON);
    await expect(bar).toHaveCount(0);
    await own.goto(`/courses/${course.id}`);
    await expect(edit).toBeVisible(SOON);
  });
});

test("from a participant the course is seen with their role and none of their data, and it ends on going somewhere else", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const course = await aCourse(page);
  const [teacher, learner] = [await person("Eva"), await person("Lea")];
  await give(page, undo, teacher, course.scope, "teacher");
  await enrol(page, await wayInto(page, undo, course.id, { name: `E2E way ${stamp()}` }), [learner.id]);
  const own = teacher.page;
  const bar = own.getByRole("region", { name: t("viewas.bar") });
  const view = own.getByRole("button", { name: t("viewas.of", { name: learner.name }) });

  await own.goto(`/courses/${course.id}/participants?q=${learner.name}`);
  await view.click();
  const dialog = own.getByRole("dialog", { name: t("viewas.title", { place: course.full_name }) });
  await expect(dialog).toContainText(t("viewas.participant", { name: learner.name, role: t("access.role.learner") }));
  await expectAccessible(own);
  await dialog.getByRole("button", { name: t("viewas.start"), exact: true }).click();
  await expect(own).toHaveURL(new RegExp(`/courses/${course.id}$`), SOON);
  await expect(bar).toBeVisible(SOON);
  await expect(own.getByText(learner.name)).toHaveCount(0);

  const other = await own.context().newPage();
  await other.goto(`/courses/${course.id}`);
  await expect(other.getByRole("region", { name: t("viewas.bar") }), "every tab of the browser sees the same").toBeVisible(SOON);

  await own.getByRole("link", { name: t("nav.messages") }).first().click();
  await expect(own.getByText(t("viewas.outside", { place: course.full_name }))).toBeVisible(SOON);
  await expect(bar).toHaveCount(0);
  await expect(own.getByRole("heading", { level: 1 })).toBeVisible(SOON);
  await expect(other.getByRole("region", { name: t("viewas.bar") }), "and leaves it with them").toHaveCount(0, SOON);
});

test("a manager sees a category as a learner in the catalogue and in its courses, and it ends in the course of another", async ({ page, undo, person }) => {
  test.setTimeout(120_000);
  const manager = await person("Marta");
  const { campus } = await read<{ readonly campus: string }>(page, "/identity/me");
  await give(page, undo, manager, campus, "manager");
  const inside = await aCourse(page);
  const { category } = await read<{ readonly category: string }>(page, `/courses/courses/${inside.id}`);
  const { name } = await read<{ readonly name: string }>(page, `/courses/categories/${category}`);
  const found = new Set<string>();
  for (const { id } of await read<readonly { readonly id: string }[]>(page, `/courses/campuses/${campus}/categories`)) {
    if (id !== category) for (const course of (await read<CoursePage>(page, `/courses/categories/${id}/courses`)).items) found.add(course.id);
  }
  const [outside] = found;
  const own = manager.page;
  const bar = own.getByRole("region", { name: t("viewas.bar") });

  await own.goto(`/admin/courses/categories/${category}`);
  await own.getByRole("button", { name: t("viewas.action"), exact: true }).click();
  await own.getByRole("dialog", { name: t("viewas.title", { place: name }) }).getByRole("button", { name: t("viewas.start"), exact: true }).click();
  await expect(own).toHaveURL(new RegExp(`/courses\\?category=${category}`), SOON);
  await expect(bar).toContainText(name, SOON);
  await own.goto(`/courses/${inside.id}`);
  await expect(own.getByRole("heading", { level: 1, name: inside.full_name })).toBeVisible(SOON);
  await expect(bar).toBeVisible();
  test.skip(!outside, "every course is in the same category");
  await own.goto(`/courses/${outside}`);
  await expect(bar).toHaveCount(0, SOON);
});
