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

/** Somebody arranges a home of their own: nobody else's changes, and it goes with them. */

import { expect, type Page } from "@playwright/test";

import { test } from "./fixtures";
import { read, self, SOON, t } from "./support";

/** A widget placed in a home. */
interface Placed {
  readonly widget: string;
  readonly y: number;
  readonly w: number;
  readonly settings: Readonly<Record<string, unknown>>;
}

/** Opens the home of somebody to arrange it; what reads a widget of theirs as it is kept. */
async function arranging(page: Page): Promise<(widget: string) => Promise<Placed | undefined>> {
  const { scope } = await self(page);
  await page.goto("/");
  await page.getByRole("heading", { level: 1 }).first().waitFor();
  await page.getByRole("switch", { name: t("editmode.label") }).check(SOON);
  return async (widget) => (await read<{ readonly placements: readonly Placed[] }>(page, `/customise/scopes/${scope}/layouts/customise.dashboard`)).placements.find((placed) => placed.widget === widget);
}

test("a widget of the home moves and resizes with the keyboard, every change is saved at once and the home of the campus stays", async ({ page: admin, person }) => {
  const { campus } = await self(admin);
  const ofTheCampus = () => read(admin, `/customise/scopes/${campus}/layouts/customise.dashboard`);
  const before = await ofTheCampus();
  const { page } = await person("Rosa");
  const kept = await arranging(page);
  const frame = page.getByRole("group", { name: new RegExp(`^${t("widget_welcome.name")}:`) }).first();
  await frame.focus();
  // Widgets rise, so it moves past the next one and back; the first change keeps the home as the person's.
  await page.keyboard.press("ArrowDown");
  await expect.poll(async () => (await kept("widget_welcome"))?.y ?? 0, SOON).toBeGreaterThan(0);
  await frame.focus();
  await page.keyboard.press("ArrowUp");
  await expect.poll(async () => (await kept("widget_welcome"))?.y, SOON).toBe(0);
  const welcome = (await kept("widget_welcome"))!;
  // Its height follows its content, so its width is what has room: narrower when it can be, wider otherwise.
  const narrowest = 6;
  await frame.focus();
  await page.keyboard.press(welcome.w > narrowest ? "Shift+ArrowLeft" : "Shift+ArrowRight");
  await expect.poll(async () => (await kept("widget_welcome"))?.w, SOON).not.toBe(welcome.w);
  const width = (await kept("widget_welcome"))!.w;
  await page.reload();
  expect((await kept("widget_welcome"))!.w, "the home is found as it was left").toBe(width);
  expect(await ofTheCampus(), "the home of the campus does not change").toEqual(before);
});

test("the settings of a widget are checked before they apply", async ({ person }) => {
  const { page } = await person("Rosa");
  await arranging(page);
  await page.getByRole("button", { name: t("dashboard.add"), exact: true }).click();
  await page.getByRole("dialog", { name: t("dashboard.add.title") }).getByRole("button", { name: new RegExp(`^${t("widget_catalogue.name")}`) }).click();
  await page.getByRole("dialog", { name: t("dashboard.add.widget", { widget: t("widget_catalogue.name") }) }).getByRole("button", { name: t("dashboard.insert") }).click();
  const catalogue = page.getByRole("group", { name: new RegExp(`^${t("widget_catalogue.name")}:`) }).first();
  await catalogue.hover();
  await catalogue.getByRole("button", { name: t("dashboard.settings") }).click();
  const panel = page.getByRole("dialog");
  const sizes = panel.getByRole("textbox", { name: t("widget_catalogue.setting.sizes") });
  await sizes.fill("5,10,XIII,20");
  await expect(panel.getByText(t("widget_catalogue.error.sizes", { max: 500 }))).toBeVisible();
  // Applying with a wrong setting keeps the dialog open, showing what is wrong.
  await panel.getByRole("button", { name: t("dashboard.apply") }).click();
  await expect(panel).toBeVisible();
  await sizes.fill("5, 10, 200");
  await panel.getByRole("button", { name: t("dashboard.apply") }).click();
  await expect(panel).toBeHidden(SOON);
});

test("a widget is added to the home and its text is written on the widget itself, in the language of the person", async ({ person }) => {
  const { page } = await person("Rosa");
  const kept = await arranging(page);
  await page.getByRole("button", { name: t("dashboard.add"), exact: true }).click();
  await page.getByRole("dialog", { name: t("dashboard.add.title") }).getByRole("button", { name: new RegExp(`^${t("widget_text.name")}`) }).click();
  const asked = page.getByRole("dialog", { name: t("dashboard.add.widget", { widget: t("widget_text.name") }) });
  await asked.getByRole("textbox", { name: t("widget_text.setting.text") }).fill("The bus leaves at eight.");
  await asked.getByRole("button", { name: t("dashboard.insert") }).click();
  const added = page.getByRole("group", { name: new RegExp(`^${t("widget_text.name")}:`) }).filter({ hasText: "The bus leaves at eight." });
  const heading = added.getByRole("textbox", { name: t("editor.text", { setting: t("widget_text.setting.heading") }) });
  await heading.click();
  await heading.pressSequentially("Notes of mine");
  // The text is kept in the language it was written in, with the others it had.
  await expect.poll(async () => JSON.stringify((await kept("widget_text"))?.settings["heading"]), SOON).toContain('"en":"Notes of mine"');
});
