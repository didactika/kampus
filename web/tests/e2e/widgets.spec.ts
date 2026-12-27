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

/** The widgets that tell what is left to do and who is in a course, in a course of the test and with people of its own. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { change, enrol, expectAccessible, read, self, SOON, stamp, t, tAccount, wayInto } from "./support";

/** The widget of what is left to do, and that of who is online. */
const [UNFINISHED, ONLINE] = ["widget_unfinished", "widget_online"];

/** Shows a widget on a kind of page of a scope, with nothing else but what that page always has. */
const showing = (page: Page, scope: string, kind: string, widget: string, always: readonly string[] = []) =>
  change(page, "PUT", `/customise/scopes/${scope}/layouts/${kind}`, { placements: [{ widget, x: 0, y: 0, w: 4, h: 5 }, ...always.map((name) => ({ widget: name, x: 4, y: 0, w: 8, h: 10 }))] });

/** A visible course of the test with an activity its learners mark done themselves, taken away when the test ends. */
async function course(page: Page, undo: (what: () => Promise<unknown>) => void) {
  const { campus } = await self(page);
  const [category] = await read<readonly { readonly id: string }[]>(page, `/courses/campuses/${campus}/categories`);
  const word = stamp();
  const made = await change<{ readonly id: string; readonly scope: string }>(page, "POST", `/courses/categories/${category!.id}/courses`, { short_name: `E2E-${word}`, full_name: `E2E course ${word}` });
  const goesTo = async (to: string) => {
    const { version } = await read<{ readonly version: number }>(page, `/courses/courses/${made.id}`);
    await change(page, "PUT", `/courses/courses/${made.id}/state`, { to }, { "If-Match": `"${version}"` });
  };
  await goesTo("published");
  undo(() => goesTo("deletion_scheduled"));
  const section = await change<{ readonly id: string }>(page, "POST", `/courses/courses/${made.id}/sections`, { title: "Unit 1" });
  const activity = await change<{ readonly id: string; readonly title: string }>(page, "POST", `/activities/sections/${section.id}/course-modules`, { type: "activities.page", title: `E2E reading ${word}`, settings: { content: "E2E" } });
  await change(page, "PUT", `/progress/course-modules/${activity.id}/rules`, { kinds: ["manual"] });
  return { ...made, name: `E2E course ${word}`, activity, way: await wayInto(page, () => undefined, made.id, { name: `E2E ${word}` }) };
}

test("a person finds on their home what they have left to do, and it goes once it is done", async ({ page: admin, undo, person }) => {
  const { id, name, activity, way } = await course(admin, undo);
  const { page, id: account } = await person("Marta");
  await enrol(admin, way, [account]);
  await showing(page, (await self(page)).scope, "customise.dashboard", UNFINISHED!);
  await page.goto("/");
  const card = page.getByRole("region", { name: t("widget_unfinished.name") });
  await expect(card.getByRole("link", { name: activity.title })).toContainText(name, SOON);
  await expectAccessible(page);
  await card.getByRole("link", { name: activity.title }).click();
  await expect(page).toHaveURL(new RegExp(`/courses/${id}/activities/${activity.id}$`));
  await change(page, "PUT", `/progress/course-modules/${activity.id}/mark`);
  await page.goto("/");
  await expect(card.getByText(t("widget_unfinished.none"))).toBeVisible(SOON);
});

test("whoever teaches sees who is in the course now, but for those who chose not to be told", async ({ page: admin, undo, person }) => {
  const { id, scope, way } = await course(admin, undo);
  const { page, id: account, name } = await person("Marta");
  await enrol(admin, way, [account]);
  await showing(admin, scope, "courses.course", ONLINE!, ["widget_course_content"]);
  await page.goto(`/courses/${id}`);
  await expect(page.getByRole("heading", { level: 1 }).first()).toBeVisible(SOON);
  await expect(page.getByRole("region", { name: t("widget_online.name") }), "a learner does not see the people of the course").toHaveCount(0);

  const card = admin.getByRole("region", { name: tAccount("widget_online.name") });
  await expect(async () => {
    await admin.goto(`/courses/${id}`);
    await expect(card.getByRole("listitem")).toHaveText([new RegExp(name)], { timeout: 3000 });
  }).toPass(SOON);
  await expectAccessible(admin);

  await page.goto("/account?tab=privacy");
  const shown = page.getByRole("switch", { name: t("privacy.online.show") });
  await shown.click();
  await expect(shown).not.toBeChecked(SOON);
  await expect.poll(async () => (await read<Readonly<Record<string, unknown>>>(page, "/users/me/preferences"))["activities.shown_online"], SOON).toBe(false);
  await admin.goto(`/courses/${id}`);
  await expect(card.getByText(tAccount("widget_online.none"))).toBeVisible(SOON);
});
