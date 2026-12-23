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
 * What changes the whole site, such as the languages it speaks: every page open would change under the other tests,
 * so these run alone, after all of them, and leave the site as they found it.
 */

import { expect, test } from "@playwright/test";

import { translator } from "../../src/i18n/bundles";
import { tAccount as t } from "./support";

// Each test changes the whole site, so they run one after another.
test.describe.configure({ mode: "serial" });

test("a language uninstalled is no longer offered, and installed again it is; the base one stays installed", async ({ page }) => {
  const installed = async () => ((await (await page.request.get("/api/v1/customise/languages")).json()) as { readonly installed: readonly string[]; readonly default: string });
  const before = await installed();
  test.skip(!before.installed.includes("es") || before.default === "es", "needs Spanish installed and another default language");
  const campus = ((await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string }).campus;
  const setting = async () =>
    ((await (await page.request.get(`/api/v1/settings/scopes/${campus}`)).json()) as { readonly key: string; readonly origin: { readonly from: string; readonly scope?: string }; readonly version: number }[]).find((s) => s.key === "customise.languages")!;
  // Whether the campus had languages of its own, so the test leaves it as it found it.
  const own = (await setting()).origin.scope === campus;
  await page.goto("/admin/appearance/languages");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.languages") })).toBeVisible();
  const base = page.getByLabel(t("admin.languages.install.of", { language: "English" }));
  await expect(base).toBeChecked();
  await expect(base).toBeDisabled();
  try {
    await page.getByLabel(t("admin.languages.install.of", { language: "Español" })).click();
    await expect.poll(async () => (await installed()).installed).toEqual(["en"]);
    // With only English installed, the page speaks English whatever the profile says, and offers no other language.
    const english = translator("en");
    await page.reload();
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.getByRole("heading", { level: 1, name: english("admin.page.languages") })).toBeVisible();
    await page.getByLabel(english("admin.languages.install.of", { language: "Español" })).click();
    await expect.poll(async () => (await installed()).installed).toEqual(["en", "es"]);
  } finally {
    const now = await setting();
    if (!own && now.origin.scope === campus) {
      await page.request.delete(`/api/v1/settings/scopes/${campus}/customise.languages`, { headers: { "X-Kampus": "1" } });
    }
    if (!(await installed()).installed.includes("es")) throw new Error("Spanish was left uninstalled");
  }
});

test("the sizes of page of the campus are set in its settings and offered by its lists", async ({ page }) => {
  type Setting = { readonly key: string; readonly value: unknown; readonly version: number; readonly locked: boolean; readonly origin: { readonly scope?: string } };
  const sizes = async () => ((await (await page.request.get("/api/v1/customise/lists")).json()) as { readonly sizes: readonly number[] }).sizes;
  const campus = ((await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string }).campus;
  const setting = async () => ((await (await page.request.get(`/api/v1/settings/scopes/${campus}`)).json()) as Setting[]).find((one) => one.key === "customise.page_sizes")!;
  const address = `/api/v1/settings/scopes/${campus}/customise.page_sizes`;
  // What the campus had, so the test leaves it exactly so: its own value, or the one it inherits.
  const original = await setting();
  const hadOwn = original.origin.scope === campus;
  const before = await sizes();
  try {
    await page.goto("/admin/settings/customise");
    await expect(page.getByRole("heading", { level: 1, name: t("admin.module.customise") })).toBeVisible();
    await page.getByRole("textbox", { name: t("customise.page_sizes"), exact: true }).fill("1, 2");
    await page.getByRole("button", { name: t("admin.save") }).click();
    await expect.poll(sizes).toEqual([1, 2]);
    await page.goto("/courses");
    const perPage = page.getByRole("combobox", { name: t("pager.perpage") });
    // The pager offers a choice only when the catalogue holds more courses than the smallest size.
    if (await perPage.isVisible()) {
      await perPage.click();
      await expect(page.getByRole("option", { name: "1", exact: true })).toBeVisible();
      await page.keyboard.press("Escape");
    }
  } finally {
    const now = await setting();
    if (hadOwn) {
      await page.request.put(address, { headers: { "X-Kampus": "1", "If-Match": `"${now.version}"` }, data: { value: original.value, locked: original.locked } });
    } else if (now.origin.scope === campus) {
      await page.request.delete(address, { headers: { "X-Kampus": "1" } });
    }
    await expect.poll(sizes).toEqual(before);
  }
});

test("the logo of the campus is sent from the theme, shown at the head of every page, and taken away", async ({ page }) => {
  const campus = ((await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string }).campus;
  const brand = async () => ((await (await page.request.get(`/api/v1/customise/scopes/${campus}/brand`)).json()) as { readonly assets: { readonly kind: string; readonly scope: string }[] }).assets;
  test.skip((await brand()).some((b) => b.kind === "logo" && b.scope === campus), "the campus has a logo of its own, which the test leaves alone");
  const pixel = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
  try {
    await page.goto("/admin/appearance/theme");
    await expect(page.getByRole("heading", { name: t("admin.brand.title") })).toBeVisible();
    await page.getByLabel(t("admin.brand.logo"), { exact: true }).setInputFiles({ name: "logo.png", mimeType: "image/png", buffer: pixel });
    await expect.poll(async () => (await brand()).some((b) => b.kind === "logo" && b.scope === campus)).toBe(true);
    await page.goto("/");
    await expect(page.getByRole("banner").getByRole("img", { name: t("app.name") })).toBeVisible();
    await page.goto("/admin/appearance/theme");
    await page.getByRole("button", { name: t("admin.brand.remove") }).first().click();
    await expect.poll(async () => (await brand()).some((b) => b.kind === "logo" && b.scope === campus)).toBe(false);
  } finally {
    if ((await brand()).some((b) => b.kind === "logo" && b.scope === campus)) await page.request.put(`/api/v1/customise/scopes/${campus}/brand/logo`, { headers: { "X-Kampus": "1" }, data: { file: null } });
  }
});
