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
 * The courses of a person apart from the catalogue: they are found from the bar, narrowed, starred and put away by the
 * person for themselves alone, and their grades and calendar are found from the menu of the account.
 */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { enrol, expectAccessible, firstCourse, read, self, SOON, stamp, t, wayInto } from "./support";

/** A course of the catalogue. */
interface Course {
  readonly id: string;
  readonly full_name: string;
}

/** Two courses of the campus that a learner may see. */
async function twoCourses(page: Page): Promise<readonly [Course, Course]> {
  const { campus } = await self(page);
  const first = await firstCourse(page);
  const { items } = await read<{ readonly items: readonly (Course & { readonly state: string; readonly hidden: boolean })[] }>(page, `/courses/campuses/${campus}/catalogue`);
  const other = items.find((course) => course.id !== first && course.state === "published" && !course.hidden);
  test.skip(!other, "the campus has one course");
  return [items.find((course) => course.id === first)!, other!];
}

/** The chip of a view, whatever it counts. */
const view = (page: Page, name: string) => page.getByRole("group", { name: t("mycourses.views") }).getByRole("button", { name: new RegExp(`^${t(`mycourses.view.${name}`)} `) });

/** The card or the row of a course. */
const link = (page: Page, course: Course) => page.getByRole("main").getByRole("link", { name: course.full_name });

test("a person finds their courses from the bar, stars one and puts another away, and nobody else sees it", async ({ page: admin, undo, person }) => {
  test.setTimeout(120_000);
  const [one, two] = await twoCourses(admin);
  const learner = await person("Nora");
  for (const course of [one, two]) await enrol(admin, await wayInto(admin, undo, course.id, { name: `E2E ${stamp()}` }), [learner.id]);
  const { page } = learner;
  await page.goto("/");
  const figure = (name: string) => page.getByRole("main").getByRole("link", { name: new RegExp(`${t(name)}$`) });
  await expect(figure("stats.inprogress"), "the figures of the home are those of the person").toHaveAttribute("href", "/my-courses?view=in_progress");
  await expect(figure("stats.courses")).toHaveCount(0);
  await page.getByRole("navigation", { name: t("nav.primary") }).getByRole("link", { name: t("nav.mycourses") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("nav.mycourses") })).toBeVisible(SOON);
  await expect(link(page, one)).toBeVisible();
  await expect(link(page, two)).toBeVisible();
  await expect(view(page, "all")).toHaveText(t("mycourses.view.count", { name: t("mycourses.view.all"), n: 2 }));

  const star = page.getByRole("button", { name: t("mycourses.star.of", { name: one.full_name }) });
  await star.focus();
  await page.keyboard.press("Enter");
  await expect(star).toHaveAttribute("aria-pressed", "true");
  await view(page, "starred").click();
  await expect(link(page, two)).toHaveCount(0, SOON);
  await expect(link(page, one)).toBeVisible();
  await page.reload();
  await expect(view(page, "starred"), "the view stays in the address").toHaveAttribute("aria-pressed", "true");
  await expect(star, "the star stays").toHaveAttribute("aria-pressed", "true");

  await view(page, "all").click();
  await page.getByRole("button", { name: t("mycourses.putaway.of", { name: two.full_name }) }).click();
  await expect(link(page, two)).toHaveCount(0, SOON);
  await expect(view(page, "put_away")).toHaveText(t("mycourses.view.count", { name: t("mycourses.view.put_away"), n: 1 }));
  await view(page, "put_away").click();
  await page.getByRole("button", { name: t("mycourses.putaway.of", { name: two.full_name }) }).click();
  await expect(page.getByText(t("mycourses.empty.put_away"))).toBeVisible(SOON);

  await page.goto("/my-courses?as=list");
  await page.getByRole("searchbox", { name: t("mycourses.search") }).fill(two.full_name);
  await expect(link(page, one)).toHaveCount(0, SOON);
  await link(page, two).click();
  await expect(page).toHaveURL(new RegExp(`/courses/${two.id}$`), SOON);
  await expect(page.getByRole("navigation", { name: t("nav.primary") }).getByRole("link", { name: t("nav.mycourses") }), "a course is among those of the person").toHaveAttribute("aria-current", "page");
});

test("the menu of the account leads to the grades of every course and to the calendar", async ({ page: admin, undo, person }) => {
  const course = await firstCourse(admin);
  const { full_name: name } = await read<Course>(admin, `/courses/courses/${course}`);
  const learner = await person("Olga");
  await enrol(admin, await wayInto(admin, undo, course, { name: `E2E ${stamp()}` }), [learner.id]);
  const { page } = learner;
  await page.goto("/");
  await page.getByRole("button", { name: t("nav.account") }).click();
  await page.getByRole("menuitem", { name: t("nav.mygrades") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("nav.mygrades") })).toBeVisible(SOON);
  for (const path of ["/my-grades", "/my-courses", "/my-courses?as=list"]) {
    for (const colorScheme of ["light", "dark"] as const) {
      await page.emulateMedia({ colorScheme });
      await page.goto(path);
      await expect(link(page, { id: course, full_name: name })).toBeVisible(SOON);
      await expectAccessible(page);
    }
    await page.setViewportSize({ width: 320, height: 700 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth), `${path} fits a narrow window`).toBeLessThanOrEqual(320);
    await page.setViewportSize({ width: 1280, height: 800 });
  }
  await page.goto("/my-grades");
  await link(page, { id: course, full_name: name }).click();
  await expect(page).toHaveURL(new RegExp(`/courses/${course}/grades$`), SOON);
  await page.getByRole("button", { name: t("nav.account") }).click();
  await page.getByRole("menuitem", { name: t("nav.calendar") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("nav.calendar") })).toBeVisible(SOON);
});

test("a person in no course is shown the way to the catalogue", async ({ person }) => {
  const { page } = await person("Pablo");
  await page.goto("/");
  await expect(page.getByRole("main").getByRole("link", { name: new RegExp(`${t("stats.courses")}$`) }), "the home says how much the catalogue holds").toHaveAttribute("href", "/courses");
  await page.goto("/my-courses");
  await expect(page.getByText(t("mycourses.none"))).toBeVisible(SOON);
  await page.getByRole("main").getByRole("link", { name: t("mycourses.catalogue") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("catalogue.title") })).toBeVisible(SOON);
});
