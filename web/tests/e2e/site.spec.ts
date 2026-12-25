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

import { expect } from "@playwright/test";

import { test } from "./fixtures";
import { accountsOf, addressOf, freshPage, MAILBOX, newPassword, signIn, takeAway, tokenFor } from "./people";
import { change, firstCourse, read, remove, self, SOON, stamp, t as english, tAccount as t } from "./support";

// Each test changes the whole site, so they run one after another.
test.describe.configure({ mode: "serial" });

test("a language uninstalled is no longer offered, and installed again it is; the base one stays installed", async ({ page, undo }) => {
  const installed = async () => ((await (await page.request.get("/api/v1/customise/languages")).json()) as { readonly installed: readonly string[]; readonly default: string });
  const before = await installed();
  test.skip(!before.installed.includes("es") || before.default === "es", "needs Spanish installed and another default language");
  const { campus } = await self(page);
  const setting = async () =>
    ((await (await page.request.get(`/api/v1/settings/scopes/${campus}`)).json()) as { readonly key: string; readonly origin: { readonly from: string; readonly scope?: string }; readonly version: number }[]).find((s) => s.key === "customise.languages")!;
  // Whether the campus had languages of its own, so the test leaves it as it found it.
  const own = (await setting()).origin.scope === campus;
  await page.goto("/admin/appearance/languages");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.languages") })).toBeVisible();
  const base = page.getByLabel(t("admin.languages.install.of", { language: "English" }));
  await expect(base).toBeChecked();
  await expect(base).toBeDisabled();
  undo(async () => {
    const now = await setting();
    if (!own && now.origin.scope === campus) {
      await page.request.delete(`/api/v1/settings/scopes/${campus}/customise.languages`, { headers: { "X-Kampus": "1" } });
    }
    if (!(await installed()).installed.includes("es")) throw new Error("Spanish was left uninstalled");
  });
  await page.getByLabel(t("admin.languages.install.of", { language: "Español" })).click();
  await expect.poll(async () => (await installed()).installed).toEqual(["en"]);
  // With only English installed, the page speaks English whatever the profile says, and offers no other language.
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.getByRole("heading", { level: 1, name: english("admin.page.languages") })).toBeVisible();
  await page.getByLabel(english("admin.languages.install.of", { language: "Español" })).click();
  await expect.poll(async () => (await installed()).installed).toEqual(["en", "es"]);
});

test("the campus is given its time zone, where whoever chose none reads the dates", async ({ page, undo }) => {
  const { campus } = await self(page);
  const zone = async () => (await read<{ readonly time_zone: string | null }>(page, "/customise/languages")).time_zone;
  test.skip((await zone()) !== null, "the campus has a time zone of its own, which the test leaves alone");
  const address = `/api/v1/settings/scopes/${campus}/customise.time_zone`;
  undo(async () => {
    if ((await zone()) !== null) await page.request.delete(address, { headers: { "X-Kampus": "1" } });
    await expect.poll(zone).toBeNull();
  });
  await page.goto("/admin/appearance/languages");
  await expect(page.getByText(t("admin.languages.zone.none"))).toBeVisible();
  await page.getByRole("combobox", { name: t("admin.languages.zone.label") }).click();
  await page.getByRole("option", { name: "Atlantic/Canary", exact: true }).click();
  await expect.poll(zone).toBe("Atlantic/Canary");
  await expect(page.getByText(t("admin.languages.zone.none"))).toBeHidden();
});

test("the sizes of page of the campus are set in its settings and offered by its lists", async ({ page, undo }) => {
  type Setting = { readonly key: string; readonly value: unknown; readonly version: number; readonly locked: boolean; readonly origin: { readonly scope?: string } };
  const sizes = async () => (await read<{ readonly sizes: readonly number[] }>(page, "/customise/lists")).sizes;
  const { campus } = await self(page);
  const setting = async () => (await read<readonly Setting[]>(page, `/settings/scopes/${campus}`)).find((one) => one.key === "customise.page_sizes")!;
  const address = `/api/v1/settings/scopes/${campus}/customise.page_sizes`;
  // What the campus had, so the test leaves it exactly so: its own value, or the one it inherits.
  const original = await setting();
  const hadOwn = original.origin.scope === campus;
  const before = await sizes();
  undo(async () => {
    const now = await setting();
    if (hadOwn) {
      await page.request.put(address, { headers: { "X-Kampus": "1", "If-Match": `"${now.version}"` }, data: { value: original.value, locked: original.locked } });
    } else if (now.origin.scope === campus) {
      await page.request.delete(address, { headers: { "X-Kampus": "1" } });
    }
    await expect.poll(sizes).toEqual(before);
  });
  await page.goto("/admin/settings/customise");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.settings.customise") })).toBeVisible();
  await page.getByRole("textbox", { name: t("customise.setting.page_sizes"), exact: true }).fill("1, 2");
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
});

test("the logo of the campus is sent from the theme, shown at the head of every page, and taken away", async ({ page, undo }) => {
  const { campus } = await self(page);
  const brand = async () => (await read<{ readonly assets: readonly { readonly kind: string; readonly scope: string }[] }>(page, `/customise/scopes/${campus}/brand`)).assets;
  test.skip((await brand()).some((b) => b.kind === "logo" && b.scope === campus), "the campus has a logo of its own, which the test leaves alone");
  const pixel = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
  undo(async () => {
    if ((await brand()).some((b) => b.kind === "logo" && b.scope === campus)) await page.request.put(`/api/v1/customise/scopes/${campus}/brand/logo`, { headers: { "X-Kampus": "1" }, data: { file: null } });
  });
  await page.goto("/admin/appearance/theme");
  await expect(page.getByRole("heading", { name: t("admin.brand.title") })).toBeVisible();
  await page.getByLabel(t("admin.brand.logo"), { exact: true }).setInputFiles({ name: "logo.png", mimeType: "image/png", buffer: pixel });
  await expect.poll(async () => (await brand()).some((b) => b.kind === "logo" && b.scope === campus)).toBe(true);
  await page.goto("/");
  await expect(page.getByRole("banner").getByRole("img", { name: t("app.name") })).toBeVisible();
  await page.goto("/admin/appearance/theme");
  await page.getByRole("button", { name: t("admin.brand.remove") }).first().click();
  await expect.poll(async () => (await brand()).some((b) => b.kind === "logo" && b.scope === campus)).toBe(false);
});

test("somebody creates their own account once the campus lets visitors do it, and signs in with it", async ({ page, undo, browser }) => {
  test.skip(!MAILBOX, "needs the mailbox of the installation");
  const { campus } = await self(page);
  const key = "identity.self_sign_up";
  type Setting = { readonly key: string; readonly value: unknown; readonly version: number; readonly origin: { readonly scope?: string } };
  const setting = async () => (await read<readonly Setting[]>(page, `/settings/scopes/${campus}`)).find((one) => one.key === key)!;
  const before = await setting();
  test.skip(before.value === true || before.origin.scope === campus, "the campus already chose who may sign up");
  const email = addressOf(`Vera-${stamp()}`);
  const password = newPassword();
  undo(async () => {
    if ((await setting()).origin.scope === campus) await change(page, "DELETE", `/settings/scopes/${campus}/${key}`);
    expect((await setting()).value).toBe(before.value);
  });
  undo(() => takeAway(page, email));

  const visitor = await freshPage(browser);
  undo(() => visitor.context().close());
  await visitor.goto("/sign-in");
  await expect(visitor.getByRole("button", { name: english("signin.submit") })).toBeVisible();
  await expect(visitor.getByRole("link", { name: english("signup.title") }), "nobody signs up where the campus does not let them").toBeHidden();

  await page.goto("/admin/people/methods/self_registration");
  await page.getByRole("switch", { name: t("identity.setting.self_sign_up") }).click();
  await page.getByRole("button", { name: t("admin.save") }).click();
  await expect.poll(async () => (await setting()).value, SOON).toBe(true);

  await visitor.reload();
  await visitor.getByRole("link", { name: english("signup.title") }).click();
  await visitor.getByRole("textbox", { name: english("recovery.email") }).fill(email);
  // The policies of the campus are accepted only where it has any.
  const policies = visitor.getByRole("checkbox", { name: english("signup.accept") });
  if (await policies.isVisible()) await policies.check();
  await visitor.getByRole("button", { name: english("signup.submit") }).click();
  await expect(visitor.getByText(english("signup.sent"))).toBeVisible(SOON);
  await visitor.goto(`/sign-up/confirm#token=${await tokenFor(page.request, email)}`);
  await visitor.getByRole("textbox", { name: english("password.new"), exact: true }).fill(password);
  await visitor.getByRole("textbox", { name: english("password.confirm"), exact: true }).fill(password);
  await visitor.getByRole("button", { name: english("password.store") }).click();
  await expect(visitor.getByText(english("activate.done"))).toBeVisible(SOON);
  await signIn(visitor, email, password);
  expect((await accountsOf(page, email)).map((account) => account.status)).toEqual(["active"]);
});

test("a word of the campus is written its own way and taken back to the one it inherits", async ({ page, undo }) => {
  const { campus } = await self(page);
  type Term = { readonly code: string; readonly language: string; readonly singular: string; readonly plural: string; readonly origin: { readonly scope?: string } };
  const term = async () => (await read<readonly Term[]>(page, `/customise/scopes/${campus}/terms?language=en`)).find((one) => one.code === "courses.section")!;
  const before = await term();
  test.skip(before.origin.scope === campus, "the campus has a word of its own, which the test leaves alone");
  undo(async () => {
    if ((await term()).origin.scope === campus) await change(page, "DELETE", `/customise/scopes/${campus}/terms/courses.section?language=en`);
    expect(await term()).toEqual(before);
  });
  await page.goto("/admin/appearance/terms?language=en");
  const word = page.getByRole("group", { name: t("courses.section.term"), exact: true });
  await word.getByRole("textbox", { name: t("admin.terms.singular") }).fill("Module");
  await word.getByRole("textbox", { name: t("admin.terms.plural") }).fill("Modules");
  await page.getByRole("button", { name: t("admin.terms.save") }).click();
  await expect(word.getByText(t("admin.origin.here"))).toBeVisible(SOON);
  expect(await term()).toMatchObject({ singular: "Module", plural: "Modules" });
  await word.getByRole("button", { name: t("admin.reset") }).click();
  await expect(word.getByText(t("admin.origin.here"))).toBeHidden(SOON);
  await expect(word.getByRole("textbox", { name: t("admin.terms.singular") })).toHaveValue(before.singular);
  expect(await term()).toEqual(before);
});

test("the colour of the campus changes every page, a value out of its bounds is refused, and the theme above comes back", async ({ page, undo }) => {
  const { campus } = await self(page);
  const colour = () => page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--k-palette-primary-main").trim().toLowerCase());
  await page.goto("/admin/appearance/theme");
  const reset = page.getByRole("button", { name: t("admin.theme.reset") });
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.theme") })).toBeVisible();
  test.skip(await reset.isVisible(), "the campus has a theme of its own, which the test leaves alone");
  const before = await colour();
  undo(async () => {
    await change(page, "DELETE", `/customise/scopes/${campus}/theme`);
    await page.goto("/admin/appearance/theme");
    expect(await colour()).toBe(before);
  });
  const save = page.getByRole("button", { name: t("admin.theme.save") });
  const stylesheet = async () => (await page.request.get(`/api/v1/customise/scopes/${campus}/theme.css`)).text();
  const original = await stylesheet();
  const radius = page.getByRole("spinbutton", { name: t("admin.theme.token.radius") });
  const inherited = await radius.inputValue();
  await radius.fill("900");
  await save.click();
  await expect(page.getByText(t("admin.theme.failed"))).toBeVisible(SOON);
  expect(await stylesheet(), "nothing of it is kept").toBe(original);
  await radius.fill(String(Number(inherited) + 4));
  await page.getByLabel(t("admin.theme.token.primary"), { exact: true }).fill("#7b1fa2");
  await save.click();
  await expect(page.getByText(t("admin.theme.saved"))).toBeVisible(SOON);
  await page.goto("/courses");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  expect(await colour(), "every page takes the colour").not.toBe(before);
  expect((await read<{ readonly tokens: Readonly<Record<string, unknown>> }>(page, `/customise/scopes/${campus}/theme`)).tokens).toMatchObject({ primary: "#7b1fa2", radius: Number(inherited) + 4 });
  expect(await stylesheet()).not.toBe(original);

  await page.goto("/admin/appearance/theme");
  await reset.click();
  await expect(reset).toBeHidden(SOON);
  expect(await stylesheet()).toBe(original);
});

test("a feature turned off leaves every course and is refused in it, and turned on again it works", async ({ page, undo }) => {
  const { campus } = await self(page);
  const code = "courses.groups";
  type Flag = { readonly code: string; readonly enabled: boolean; readonly origin: { readonly from: string; readonly scope?: string; readonly locked?: boolean } };
  const flag = () => read<Flag>(page, `/customise/scopes/${campus}/flags/${code}`);
  const enabled = async () => (await flag()).enabled;
  test.skip(!(await enabled()), "the campus works without groups");
  const course = await firstCourse(page);
  const name = `E2E group ${stamp()}`;
  const groups = async () => (await read<readonly { readonly id: string; readonly name: string }[]>(page, `/courses/courses/${course}/groups`)).filter((group) => group.name === name);
  const before = await flag();
  const set = before.origin.from === "scope" && before.origin.scope === campus;
  undo(() => (set ? change(page, "PUT", `/customise/scopes/${campus}/flags/${code}`, { enabled: true, locked: before.origin.locked ?? false }) : change(page, "DELETE", `/customise/scopes/${campus}/flags/${code}`)));
  undo(async () => {
    for (const group of await groups()) await remove(page, `/courses/groups/${group.id}`);
  });
  const turn = async (on: boolean) => {
    await page.goto("/admin/appearance/features");
    await page.getByRole("switch", { name: t(`${code}.flag`) }).click();
    await expect.poll(enabled, SOON).toBe(on);
  };
  const add = async () => {
    await page.goto(`/courses/${course}/participants?tab=groups`);
    await page.getByRole("button", { name: t("participants.groups.add"), exact: true }).click();
    const adding = page.getByRole("dialog", { name: t("participants.groups.add") });
    await adding.getByRole("textbox", { name: t("participants.groups.name") }).fill(name);
    await adding.getByRole("button", { name: t("participants.groups.create") }).click();
    return adding;
  };
  await turn(false);
  await page.goto(`/courses/${course}/participants?tab=groups`);
  await expect(page.getByRole("tab", { name: t("participants.tab.people") })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("tab", { name: t("participants.tab.groups") })).toHaveCount(0);
  const refused = await page.request.post(`/api/v1/courses/courses/${course}/groups`, { headers: { "X-Kampus": "1" }, data: { name } });
  expect(((await refused.json()) as { readonly code: string }).code).toBe("customise.feature_off");
  expect(await groups()).toEqual([]);
  await turn(true);
  await expect(await add()).toBeHidden(SOON);
  expect(await groups()).toHaveLength(1);

  // Left as it is by default, the campus says nothing of it.
  await page.goto("/admin/appearance/features");
  const reset = page.getByRole("button", { name: t("admin.features.reset.of", { name: t(`${code}.flag`) }) });
  await reset.click();
  await expect(reset).toBeHidden(SOON);
  expect((await flag()).origin.scope).not.toBe(campus);
});
