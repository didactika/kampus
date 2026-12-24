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
// @package   web/tests
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** The administration of plugins: the list of every one, a package that is not one, and the publishers that are trusted. */

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { change, expectAccessible, read, SOON, stamp, t } from "./support";

test("every plugin is with those of its type, and is found by its name and its origin", async ({ page }) => {
  await page.goto("/admin/plugins");
  const widgets = page.getByRole("list", { name: t("plugins.types.widget"), exact: true });
  const list = page.getByRole("list", { name: t("plugins.types.outline"), exact: true });
  await expect(widgets.getByRole("link", { name: t("widget_text.name"), exact: true })).toBeVisible();
  await page.getByRole("searchbox", { name: t("plugins.admin.search") }).fill(t("outline_sections.about"));
  await expect(widgets).toHaveCount(0, SOON);
  await expect(list.getByRole("listitem")).toHaveCount(1);
  await expect(page).toHaveURL(/\?q=/);

  await list.getByRole("link").click();
  await expect(page.getByRole("heading", { level: 1, name: t("outline_sections.name") })).toBeVisible();
  await expect(page.getByText(t("plugins.origin.native"))).toBeVisible();
  await expect(page.getByRole("button", { name: t("plugins.admin.disable") })).toHaveCount(0);

  await page.goto("/admin/plugins?origin=installed&type=outline");
  await expect(page.getByText(t("plugins.admin.none"))).toBeVisible();
});

test("a file that is not a package is refused, and says why", async ({ page }) => {
  await page.goto("/admin/plugins");
  await page.getByRole("button", { name: t("plugins.admin.install") }).click();
  const dialog = page.getByRole("dialog", { name: t("plugins.admin.install") });
  await dialog.locator("input[type=file]").setInputFiles({ name: "notes.kplugin", mimeType: "application/octet-stream", buffer: Buffer.from("not a package") });
  await expect(dialog.getByRole("alert")).toContainText(t("plugins.refused.package_invalid"));
  await expectAccessible(page);
  await dialog.getByRole("button", { name: t("action.cancel") }).click();
  await expect(dialog).toBeHidden();
});

test("a publisher is accepted by its key, and only by one", async ({ page, undo }) => {
  const name = `org.example.${stamp()}`;
  const key = Buffer.from(crypto.getRandomValues(new Uint8Array(32))).toString("base64");
  undo(async () => {
    const all = await read<readonly { readonly id: string; readonly name: string }[]>(page, "/plugins/publishers");
    for (const one of all.filter((p) => p.name === name)) await change(page, "DELETE", `/plugins/publishers/${one.id}`);
  });
  await page.goto("/admin/plugins/publishers");
  await page.getByRole("button", { name: t("plugins.publishers.trust") }).first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel(t("plugins.publishers.name")).fill(name);
  await dialog.getByLabel(t("plugins.publishers.key")).fill("short");
  await dialog.getByRole("button", { name: t("plugins.publishers.trust.do") }).click();
  await expect(dialog.getByText(t("plugins.publishers.key.wrong"))).toBeVisible();
  await dialog.getByLabel(t("plugins.publishers.key")).fill(key);
  await dialog.getByRole("button", { name: t("plugins.publishers.trust.do") }).click();
  const added = page.getByRole("listitem").filter({ hasText: name });
  await expect(added).toBeVisible(SOON);

  await added.getByRole("button", { name: t("plugins.publishers.remove.of", { name }) }).click();
  await page.getByRole("dialog").getByRole("button", { name: t("plugins.publishers.remove"), exact: true }).click();
  await expect(page.getByText(t("plugins.publishers.removed"))).toBeVisible(SOON);
  await expect(added).toHaveCount(0, SOON);
});
