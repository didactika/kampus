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


/** What a signed-in person does in the campus: the home, the catalogue, a course, the notifications and the account. */

import { expect, test } from "@playwright/test";

import { expectAccessible, tAccount as t } from "./support";

test("the home greets the person and offers the edit mode to whoever may arrange it", async ({ page }) => {
  await page.goto("/");
  // The welcome may carry a heading the campus wrote, so the test asks only for a heading with text.
  await expect(page.getByRole("heading", { level: 1 }).first()).toHaveText(/\S/);
  await expect(page.getByRole("heading", { name: t("catalogue.title") })).toBeVisible();
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  // The switch shows once the page has offered it, a moment after it renders.
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  if (await mode.isVisible()) {
    await mode.check();
    await expect(page.getByRole("button", { name: t("dashboard.reset") })).toBeVisible();
    await mode.uncheck();
    await expect(page.getByRole("button", { name: t("dashboard.reset") })).toBeHidden();
  }
});

test("the catalogue searches, keeps the search in the address and shows a list", async ({ page }) => {
  await page.goto("/courses");
  const counter = page.getByText(/^\d+ courses?$/);
  const before = Number((await counter.textContent())!.split(" ")[0]);
  await page.getByRole("searchbox", { name: t("catalogue.search") }).fill("zzzz-nothing");
  await expect(page.getByText(t("catalogue.nomatch"))).toBeVisible();
  await expect(page).toHaveURL(/q=zzzz-nothing/);
  await page.getByRole("button", { name: t("catalogue.reset") }).click();
  await expect(counter).toHaveText(t("catalogue.found", { n: before }));
  await page.getByRole("button", { name: t("view.list") }).click();
  await expect(page).toHaveURL(/view=list/);
});

test("a course opens from the catalogue with its content", async ({ page }) => {
  await page.goto("/courses");
  const first = page.locator('a[href^="/courses/"]').first();
  const name = (await first.getByRole("heading").textContent())!.trim();
  await first.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(name);
  await expect(page.getByRole("region", { name: t("course.tab.content") })).toBeVisible();
});

test("the notifications switch between all and unread, and lead to their preferences", async ({ page }) => {
  await page.goto("/notifications");
  await expect(page.getByRole("heading", { level: 1, name: t("notifications.title") })).toBeVisible();
  await page.getByRole("tab", { name: new RegExp(t("notifications.tab.unread")) }).click();
  await expect(page).toHaveURL(/unread=1/);
  await page.getByRole("main").getByRole("link", { name: t("notifications.preferences") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("prefs.title") })).toBeVisible();
});

test("the account shows the profile and the security of the person", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: t("nav.account") }).click();
  await page.getByRole("menuitem", { name: t("account.title") }).click();
  await expect(page).toHaveURL(/\/account$/);
  await expect(page.getByLabel(t("profile.given"))).toBeVisible();
  await page.getByRole("tab", { name: t("account.tab.security") }).click();
  await expect(page.getByRole("heading", { name: t("sessions.title") })).toBeVisible();
});

test("changing the password refuses a new one with spaces before sending it", async ({ page }) => {
  await page.goto("/account?tab=security");
  const form = page.getByRole("form", { name: t("password.title") });
  await form.getByRole("textbox", { name: t("password.new"), exact: true }).fill("with a space");
  await expect(form.getByText(t("password.rule.whitespace"))).toBeVisible();
  await form.getByRole("textbox", { name: t("password.new"), exact: true }).fill("without-a-space");
  await expect(form.getByText(t("password.rule.whitespace"))).toBeHidden();
  await expect(form.getByText(t("password.hint"))).toBeVisible();
});

test("the security of the account offers an authenticator app with its QR code and key", async ({ page }) => {
  await page.goto("/account?tab=security");
  await expect(page.getByRole("heading", { name: t("factors.title") })).toBeVisible();
  await page.getByRole("button", { name: t("factors.add.totp") }).click();
  const dialog = page.getByRole("dialog", { name: t("factors.add.totp") });
  await expect(dialog.getByRole("img", { name: t("totp.qr") })).toBeVisible();
  await expect(dialog.getByText(t("totp.secret"), { exact: true })).toBeVisible();
  await dialog.getByRole("button", { name: t("action.cancel") }).click();
  await expect(dialog).toBeHidden();
});

test("the profile offers its unsaved changes in a floating bar and asks before leaving them", async ({ page }) => {
  await page.goto("/account");
  const given = page.getByRole("textbox", { name: t("profile.given") });
  const before = await given.inputValue();
  await given.fill(`${before}-x`);
  const bar = page.getByRole("region", { name: t("account.tab.profile") });
  await expect(bar).toContainText(t("changes.unsaved"));
  await page.getByRole("navigation", { name: t("nav.primary") }).getByRole("link").first().click();
  const leave = page.getByRole("dialog", { name: t("leave.title") });
  await expect(leave).toBeVisible();
  await leave.getByRole("button", { name: t("leave.stay") }).click();
  await expect(page).toHaveURL(/\/account$/);
  await bar.getByRole("button", { name: t("changes.discard") }).click();
  await expect(given).toHaveValue(before);
  await expect(bar).toBeHidden();
});

test("a widget of the home moves and resizes with the keyboard and every change is saved at once", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("heading", { level: 1 }).first().waitFor();
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  // The switch shows once the page has offered it, a moment after it renders.
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  test.skip(!(await mode.isVisible()), "the account cannot arrange the home");
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { campus: string; scope: string };
  // The home is personal: what the person arranges is kept in their own scope, and the campus keeps its own.
  const layout = `/api/v1/customise/scopes/${me.scope}/layouts/customise.dashboard`;
  const campusLayout = `/api/v1/customise/scopes/${me.campus}/layouts/customise.dashboard`;
  const campusBefore = await (await page.request.get(campusLayout)).text();
  type Placed = { widget: string; x: number; y: number; w: number; h: number; settings: unknown };
  type Read = { placements: Placed[]; origin: { from: string; scope?: string } };
  const read = async () => (await (await page.request.get(layout)).json()) as Read;
  const welcomeOf = async () => (await read()).placements.find((p) => p.widget === "widget_welcome");
  const start = await read();
  const own = start.origin.from === "scope" && start.origin.scope === me.scope;
  const before = start.placements;
  const welcome = before.find((p) => p.widget === "widget_welcome");
  test.skip(!welcome, "the home has no welcome");
  await mode.check();
  try {
    const frame = page.getByRole("group", { name: new RegExp(`^${t("widget_welcome.name")}:`) }).first();
    await frame.focus();
    // Up or down moves it past the next widget, since widgets rise and a plain row would settle back: up when it is
    // below another, down otherwise, and then back.
    const [there, back] = welcome!.y > 0 ? ["ArrowUp", "ArrowDown"] : ["ArrowDown", "ArrowUp"];
    await page.keyboard.press(there);
    await expect.poll(async () => (await welcomeOf())?.y, { timeout: 5000 }).not.toBe(welcome!.y);
    expect(await (await page.request.get(campusLayout)).text(), "the home of the campus does not change").toBe(campusBefore);
    await frame.focus();
    await page.keyboard.press(back);
    await expect.poll(async () => (await welcomeOf())?.y, { timeout: 5000 }).toBe(welcome!.y);
    // Shift and an arrow resize it, within the sizes the widget declares: narrower when it can be, wider otherwise.
    // Its height follows its content, never taller than what it shows, so the width is what always has room.
    const narrowest = 6;
    await frame.focus();
    await page.keyboard.press(welcome!.w > narrowest ? "Shift+ArrowLeft" : "Shift+ArrowRight");
    await expect.poll(async () => (await welcomeOf())?.w, { timeout: 5000 }).not.toBe(welcome!.w);
  } finally {
    // Leaving the mode saves whatever is still pending, so nothing the page saves lands after the home is restored.
    if (await mode.isChecked()) await mode.uncheck();
    await page.waitForLoadState("networkidle");
    // The home of the person is left exactly as it was: their own arrangement, or the campus's when they had none.
    if (own) {
      await page.request.put(layout, { headers: { "x-kampus": "1" }, data: { placements: before.map(({ widget, x, y, w, h, settings }) => ({ widget, x, y, w, h, settings })) } });
    } else {
      await page.request.delete(layout, { headers: { "x-kampus": "1" } });
    }
  }
});

test("the settings of a widget are checked before they apply", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("heading", { level: 1 }).first().waitFor();
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  test.skip(!(await mode.isVisible()), "the account cannot arrange the home");
  await mode.check();
  const catalogue = page.getByRole("group", { name: new RegExp(`^${t("widget_catalogue.name")}:`) }).first();
  test.skip(!(await catalogue.isVisible()), "the home has no catalogue");
  await catalogue.hover();
  await catalogue.getByRole("button", { name: t("dashboard.settings") }).click();
  const panel = page.getByRole("dialog");
  const sizes = panel.getByRole("textbox", { name: t("setting.sizes") });
  await sizes.fill("5,10,XIII,20");
  await expect(panel.getByText(t("setting.error.sizes", { max: 500 }))).toBeVisible();
  // Applying with a wrong setting keeps the dialog open, showing what is wrong.
  await panel.getByRole("button", { name: t("dashboard.apply") }).click();
  await expect(panel).toBeVisible();
  await sizes.fill("5, 10, 200");
  await expect(panel.getByRole("button", { name: t("dashboard.apply") })).toBeEnabled();
  await panel.getByRole("button", { name: t("dashboard.cancel") }).first().click();
  await mode.uncheck();
});

test("a course being arranged keeps its content and summary: they move, but are never removed", async ({ page }) => {
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await page.getByRole("heading", { level: 1 }).first().waitFor();
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  test.skip(!(await mode.isVisible()), "the account cannot arrange the course");
  await mode.check();
  try {
    for (const widget of ["widget_course_content", "widget_course_summary"]) {
      const frame = page.getByRole("group", { name: new RegExp(`^${t(`${widget}.name`)}:`) });
      await expect(frame, `${widget} is on the page`).toHaveCount(1);
      await frame.hover();
      await expect(frame.getByRole("button", { name: t("dashboard.remove") })).toHaveCount(0);
      await expect(frame.getByRole("img", { name: t("grid.fixed") })).toBeVisible();
    }
  } finally {
    // Nothing was changed, so leaving the mode saves nothing.
    await mode.uncheck();
  }
});

test("a text of the home is written on the widget itself and kept per language", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("heading", { level: 1 }).first().waitFor();
  const mode = page.getByRole("switch", { name: t("editmode.label") });
  await mode.waitFor({ timeout: 5000 }).catch(() => undefined);
  test.skip(!(await mode.isVisible()), "the account cannot arrange the home");
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { scope: string };
  const layout = `/api/v1/customise/scopes/${me.scope}/layouts/customise.dashboard`;
  type Placed = { widget: string; x: number; y: number; w: number; h: number; pinned: boolean; settings: Record<string, unknown> };
  const read = async () => (await (await page.request.get(layout)).json()) as { placements: Placed[]; origin: { from: string; scope?: string } };
  const start = await read();
  const own = start.origin.from === "scope" && start.origin.scope === me.scope;
  test.skip(!start.placements.some((p) => p.widget === "widget_text"), "the home has no text widget");
  await mode.check();
  try {
    const heading = page.getByRole("textbox", { name: t("editor.text", { setting: "heading" }) }).first();
    await heading.click();
    await heading.press("End");
    await heading.pressSequentially(" e2e");
    // The text is kept in the language it was written in, with the others it had.
    await expect
      .poll(async () => JSON.stringify((await read()).placements.find((p) => p.widget === "widget_text")?.settings["heading"]), { timeout: 5000 })
      .toContain("e2e");
  } finally {
    if (await mode.isChecked()) await mode.uncheck();
    await page.waitForLoadState("networkidle");
    if (own) {
      await page.request.put(layout, { headers: { "x-kampus": "1" }, data: { placements: start.placements.map(({ widget, x, y, w, h, pinned, settings }) => ({ widget, x, y, w, h, pinned, settings })) } });
    } else {
      await page.request.delete(layout, { headers: { "x-kampus": "1" } });
    }
  }
});

test("every page of the campus has its frame: the notifications, the language and the foot with the version", async ({ page }) => {
  await page.goto("/courses");
  await page.getByRole("button", { name: t("nav.account") }).click();
  await page.getByRole("menuitem", { name: new RegExp(t("nav.language.title")) }).click();
  await expect(page.getByRole("menu").last().getByRole("menuitem")).not.toHaveCount(0);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("contentinfo")).toContainText(t("footer.version", { version: "0.1.0" }));
  // The bell, which names the unread ones, and not the item of the main menu of the same name.
  await page.getByRole("banner").locator('a[href="/notifications"][aria-label]').click();
  await expect(page.getByRole("heading", { level: 1, name: t("notifications.title") })).toBeVisible();
});

test("the administration is found from the bar, searched, and a setting is saved here and inherited again", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("banner").getByRole("link", { name: t("nav.admin") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("admin.title") })).toBeVisible();
  await page.getByRole("searchbox", { name: t("admin.search.all") }).fill("password");
  await page.getByRole("link", { name: /Shortest password/ }).click();
  await expect(page).toHaveURL(/\/admin\/settings\/identity#identity\.password_min_length$/);
  const row = page.getByRole("group", { name: "Shortest password" });
  const field = row.getByRole("spinbutton");
  // Only a setting that takes the default is changed, so taking the inherited value again leaves the campus as it was.
  const before = await field.inputValue();
  const defaulted = row.getByText(t("admin.default", { value: before }));
  test.skip(await defaulted.isVisible(), "the campus sets this value itself");
  try {
    await field.fill(String(Number(before) + 1));
    await expect(row.getByText(t("admin.unsaved"))).toBeVisible();
    await page.getByRole("button", { name: t("admin.save") }).click();
    await expect(page.getByText(t("admin.saved"))).toBeVisible();
    await expect(defaulted).toBeVisible();
    await row.getByRole("button", { name: t("admin.actions.of", { name: "Shortest password" }) }).click();
    await page.getByRole("menuitem", { name: t("admin.history") }).click();
    await expect(page.getByRole("dialog").getByText(t("admin.history.set", { value: String(Number(before) + 1) })).first()).toBeVisible();
    await page.getByRole("button", { name: t("action.close") }).click();
    await row.getByRole("button", { name: t("admin.actions.of", { name: "Shortest password" }) }).click();
    await page.getByRole("menuitem", { name: t("admin.reset") }).click();
    await expect(defaulted).toBeHidden();
  } finally {
    // Whatever failed, the campus takes the inherited value again.
    await page.evaluate(async () => {
      const me = (await (await fetch("/api/v1/identity/me")).json()) as { campus: string };
      await fetch(`/api/v1/settings/scopes/${me.campus}/identity.password_min_length`, { method: "DELETE", headers: { "X-Kampus": "1" } });
    });
  }
});

test("the matrix of roles changes a value at once and the check explains why a person may", async ({ page }) => {
  await page.goto("/admin/roles");
  await page.getByLabel(t("admin.roles.search")).fill("access.view_as");
  const cell = page.getByRole("button", { name: /^Mentor, access\.view_as: / });
  const before = (await cell.getAttribute("aria-label"))!.split(": ").pop()!;
  const choices = ["allow", "deny", "forbid", "none"] as const;
  const original = choices.find((c) => t(`access.value.${c}`) === before)!;
  const other = original === "deny" ? "allow" : "deny";
  try {
    await cell.click();
    await page.getByRole("menuitem", { name: t(`access.value.${other}`) }).click();
    await expect(page.getByText(t("admin.roles.saved"))).toBeVisible();
    await expect(cell).toHaveAccessibleName(`Mentor, access.view_as: ${t(`access.value.${other}`)}`);
  } finally {
    // Whatever failed, the role gives the permission what it gave before.
    await cell.click();
    await page.getByRole("menuitem", { name: t(`access.value.${original}`) }).click();
    await expect(cell).toHaveAccessibleName(`Mentor, access.view_as: ${before}`);
  }

  await page.getByRole("navigation", { name: t("admin.sections") }).getByRole("link", { name: t("admin.page.check") }).click();
  await page.getByLabel(t("admin.account.search")).fill("admin");
  await page.getByRole("listitem").getByRole("button").first().click();
  await page.getByRole("button", { name: t("admin.explain.check") }).click();
  await expect(page.getByRole("heading", { name: t("admin.explain.allowed") })).toBeVisible();
});

test("the accounts of the campus are found, chosen together and opened", async ({ page }) => {
  await page.goto("/admin/people");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.people") })).toBeVisible();
  await page.getByLabel(t("admin.people.search")).fill("admin");
  const row = page.getByRole("row", { name: /admin/ }).first();
  await expect(row).toBeVisible();
  await row.getByRole("checkbox").check();
  await expect(page.getByRole("toolbar", { name: t("admin.people.bulk") })).toBeVisible();
  await page.getByRole("button", { name: t("admin.people.unchoose") }).click();
  await row.getByRole("link").click();
  await expect(page.getByRole("tab", { name: t("admin.people.tab.profile") })).toHaveAttribute("aria-selected", "true");
  await page.getByRole("tab", { name: t("admin.people.tab.roles") }).click();
  await expect(page.getByRole("heading", { name: t("admin.people.roles.held") })).toBeVisible();
});

test("the courses of the campus are browsed by category and a course opens with its fields", async ({ page }) => {
  await page.goto("/admin/courses");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.courses") })).toBeVisible();
  const tree = page.getByRole("navigation", { name: t("admin.courses.tree") });
  await tree.getByRole("link").first().click();
  await expect(page).toHaveURL(/category=/);
  const course = page.locator("tbody a").first();
  const name = (await course.textContent())!.trim();
  await course.click();
  await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
  await expect(page.getByLabel(t("admin.courses.field.full_name"))).toHaveValue(name);
});

test("a role opens with its permissions by module, found by their names", async ({ page }) => {
  await page.goto("/admin/roles");
  await page.getByRole("link", { name: t("access.role.teacher"), exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await page.getByLabel(t("admin.roles.search")).fill(t("access.review.permission"));
  const row = page.getByRole("group", { name: t("access.review.permission") });
  await expect(row).toBeVisible();
  await expect(row.getByRole("button", { pressed: true })).toHaveCount(1);
});

test("an administrator keeps the permissions of its template, and people of a role are listed on its page", async ({ page }) => {
  await page.goto("/admin/roles");
  await expect(page.getByRole("img", { name: new RegExp(t("admin.roles.protected")) }).first()).toBeVisible();
  await page.getByRole("link", { name: t("access.role.campus_administrator"), exact: true }).click();
  await expect(page.getByRole("heading", { name: t("admin.roles.members") })).toBeVisible();
  await expect(page.getByText(t("admin.roles.protected")).first()).toBeVisible();
});

test("the access methods open their own settings, and the outline of courses is chosen among the installed", async ({ page }) => {
  await page.goto("/admin/people/methods");
  await page.getByRole("link", { name: new RegExp(t("admin.method.self_registration")) }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("admin.method.self_registration") })).toBeVisible();
  await expect(page.getByRole("group", { name: "Visitors may sign up by themselves" })).toBeVisible();
  await page.goto("/admin/settings/courses");
  await expect(page.getByRole("combobox", { name: "Presentation of the course content" })).toBeVisible();
});

test("the dialog to create an account asks for what it needs before creating", async ({ page }) => {
  await page.goto("/admin/people");
  await page.getByRole("button", { name: t("admin.people.create") }).click();
  const dialog = page.getByRole("dialog");
  const create = dialog.getByRole("button", { name: t("admin.people.create") });
  await expect(create).toBeDisabled();
  await dialog.getByLabel(t("admin.people.email")).fill("someone@example.org");
  await dialog.getByLabel(t("admin.people.password")).fill("a-long-enough-password-1");
  await expect(create).toBeEnabled();
  await dialog.getByRole("button", { name: t("action.cancel") }).click();
  await expect(dialog).toBeHidden();
});

test("the appearance of the campus: theme, menus, terminology and features open with their values", async ({ page }) => {
  await page.goto("/admin/appearance/theme");
  await expect(page.getByRole("heading", { level: 1, name: t("admin.page.theme") })).toBeVisible();
  await expect(page.getByLabel(t("admin.theme.token.primary"))).toHaveValue(/^#[0-9a-f]{6}$/);
  await page.goto("/admin/appearance/menus");
  await expect(page.getByRole("tab", { name: t("admin.menus.kind.customise.main") })).toHaveAttribute("aria-selected", "true");
  await page.getByRole("tab", { name: t("admin.menus.kind.customise.footer") }).click();
  await expect(page).toHaveURL(/kind=customise\.footer/);
  await page.goto("/admin/appearance/terms");
  await expect(page.getByRole("group", { name: t("courses.course.term") })).toBeVisible();
  await page.goto("/admin/appearance/features");
  await expect(page.getByRole("switch").or(page.getByRole("checkbox")).first()).toBeVisible();
});

test("the page of an account shows where the person is signed in, and several people are invited from a checked list", async ({ page }) => {
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string };
  await page.goto(`/admin/people/${me.id}?tab=sessions`);
  await expect(page.getByRole("tab", { name: t("admin.people.tab.sessions") })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("list", { name: t("sessions.title") })).toBeVisible();
  await expect(page.getByRole("button", { name: t("sessions.everywhere") })).toBeVisible();

  await page.goto("/admin/people");
  await page.getByRole("button", { name: t("admin.people.more") }).click();
  await page.getByRole("menuitem", { name: t("admin.people.many") }).click();
  const dialog = page.getByRole("dialog", { name: t("admin.people.many") });
  await dialog.getByRole("textbox", { name: t("admin.people.many.emails") }).fill("first@example.org, not an email\nfirst@example.org; second@example.org");
  await expect(dialog.getByText(t("admin.people.many.count", { n: 2 }))).toBeVisible();
  await expect(dialog.getByText(t("admin.people.many.invalid", { n: 1, first: "not an email" }))).toBeVisible();
  await expect(dialog.getByRole("button", { name: t("admin.people.many.send", { n: 2 }) })).toBeEnabled();
  await dialog.getByRole("button", { name: t("action.cancel") }).click();
  await expect(dialog).toBeHidden();
});

test("a person is added to a system group by hand, from the group and from the list, and taken out again", async ({ page }) => {
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly campus: string; readonly username: string };
  type Group = { readonly id: string; readonly code: string; readonly name: string };
  const groups = `/api/v1/users/scopes/${me.campus}/system-groups`;
  // The group of these tests is made once and kept, since a system group is not removed.
  let group = ((await (await page.request.get(groups)).json()) as Group[]).find((g) => g.code === "e2e_staff");
  if (!group) {
    await page.goto("/admin/people/groups");
    await page.getByRole("button", { name: t("admin.groups.create") }).click();
    const dialog = page.getByRole("dialog", { name: t("admin.groups.create") });
    await dialog.getByRole("textbox", { name: t("admin.groups.name") }).fill("E2E staff");
    await dialog.getByRole("button", { name: t("admin.groups.create") }).click();
    await expect(page).toHaveURL(/\/admin\/people\/groups\/[0-9a-f-]+$/);
    group = ((await (await page.request.get(groups)).json()) as Group[]).find((g) => g.code === "e2e_staff")!;
  }
  const member = `/api/v1/users/system-groups/${group.id}/members/${me.id}`;
  try {
    await page.goto(`/admin/people/groups/${group.id}`);
    await page.getByRole("searchbox", { name: t("admin.account.search") }).fill(me.username);
    await page.getByRole("button", { name: new RegExp(me.username) }).first().click();
    await page.getByRole("button", { name: t("admin.groups.add.do") }).click();
    const row = page.getByRole("list", { name: t("admin.groups.members") }).getByRole("listitem").filter({ hasText: me.username });
    await expect(row).toBeVisible();
    await row.getByRole("button", { name: t("admin.groups.remove") }).click();
    await expect(row).toBeHidden();

    // From the list of accounts, the accounts chosen join the group together.
    const members = async () => ((await (await page.request.get(`/api/v1/users/system-groups/${group.id}/members`)).json()) as { readonly account: string }[]).map((m) => m.account);
    await page.goto("/admin/people");
    await page.getByLabel(t("admin.people.search")).fill(me.username);
    const account = page.getByRole("row", { name: new RegExp(me.username) }).first();
    await expect(account).toBeVisible();
    await account.getByRole("checkbox").check();
    await page.getByRole("toolbar", { name: t("admin.people.bulk") }).getByRole("button", { name: t("admin.people.give.group") }).click();
    const dialog = page.getByRole("dialog", { name: t("admin.people.give.group") });
    await dialog.getByRole("combobox", { name: t("admin.people.give.group.label") }).click();
    await page.getByRole("option", { name: group.name }).click();
    await dialog.getByRole("button", { name: t("admin.people.give.group.do") }).click();
    await expect(dialog).toBeHidden();
    await expect.poll(members).toContain(me.id);
  } finally {
    await page.request.delete(member, { headers: { "X-Kampus": "1" } });
  }
});

test("a role and a permission are given in a category and taken back, and courses chosen are offered a move", async ({ page }) => {
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly username: string };
  await page.goto("/admin/courses");
  await page.getByRole("navigation", { name: t("admin.courses.tree") }).getByRole("link").first().click();
  await expect(page).toHaveURL(/category=/);
  const category = new URL(page.url()).searchParams.get("category")!;
  const scope = ((await (await page.request.get(`/api/v1/courses/categories/${category}`)).json()) as { readonly scope: string }).scope;
  const grants = async () => ((await (await page.request.get(`/api/v1/access/scopes/${scope}/grants`)).json()) as { readonly id: string; readonly principal: string; readonly origin: string }[]).filter((g) => g.principal === me.id && g.origin === "manual");
  const overrides = async () => ((await (await page.request.get(`/api/v1/access/scopes/${scope}/overrides`)).json()) as { readonly role: string; readonly permission: string }[]);
  const before = { grants: (await grants()).map((g) => g.id), overrides: (await overrides()).map((o) => `${o.role}:${o.permission}`) };

  // Courses chosen are offered a move to another category.
  const first = page.getByRole("checkbox", { name: new RegExp(`^${t("admin.courses.choose.one", { name: "" })}`) }).first();
  if (await first.isVisible()) {
    await first.check();
    await page.getByRole("toolbar", { name: t("admin.courses.bulk") }).getByRole("button", { name: t("admin.courses.move") }).click();
    const dialog = page.getByRole("dialog");
    await expect(dialog.getByRole("list", { name: t("admin.courses.tree") })).toBeVisible();
    await expect(dialog.getByRole("button", { name: t("admin.courses.move.do") })).toBeDisabled();
    await dialog.getByRole("button", { name: t("action.cancel") }).click();
  }

  try {
    await page.goto(`/admin/courses/categories/${category}?tab=roles`);
    await page.getByRole("searchbox", { name: t("admin.account.search") }).fill(me.username);
    await page.getByRole("button", { name: new RegExp(me.username) }).first().click();
    await page.getByRole("button", { name: t("admin.scope.grants.do") }).click();
    await expect.poll(async () => (await grants()).length).toBeGreaterThan(before.grants.length);
    const given = page.getByRole("list", { name: t("admin.scope.grants.title") }).getByRole("listitem").filter({ hasText: me.username }).filter({ has: page.getByRole("button", { name: t("admin.scope.grants.take") }) }).last();
    await given.getByRole("button", { name: t("admin.scope.grants.take") }).click();
    await expect.poll(async () => (await grants()).length).toBe(before.grants.length);

    await page.goto(`/admin/courses/categories/${category}?tab=permissions`);
    await page.getByRole("button", { name: t("admin.scope.overrides.add") }).first().click();
    const dialog = page.getByRole("dialog", { name: t("admin.scope.overrides.add") });
    await dialog.getByRole("combobox", { name: t("admin.scope.overrides.permission") }).click();
    await page.getByRole("option").nth(1).click();
    await dialog.getByRole("button", { name: t("admin.scope.overrides.add") }).click();
    await expect.poll(async () => (await overrides()).length).toBe(before.overrides.length + 1);
    const added = (await overrides()).find((o) => !before.overrides.includes(`${o.role}:${o.permission}`))!;
    const named = t(`${added.permission}.permission`);
    const row = page.getByRole("list", { name: t("admin.scope.overrides.title") }).getByRole("listitem").filter({ hasText: named === `${added.permission}.permission` ? added.permission : named });
    await row.first().getByRole("button", { name: t("admin.scope.overrides.remove") }).click();
    await expect.poll(async () => (await overrides()).length).toBe(before.overrides.length);
  } finally {
    for (const grant of await grants()) if (!before.grants.includes(grant.id)) await page.request.delete(`/api/v1/access/grants/${grant.id}`, { headers: { "X-Kampus": "1" } });
    for (const o of await overrides()) {
      if (!before.overrides.includes(`${o.role}:${o.permission}`)) await page.request.put(`/api/v1/access/scopes/${scope}/overrides/${o.role}/${encodeURIComponent(o.permission)}`, { headers: { "X-Kampus": "1" }, data: { value: null } });
    }
  }
});

test("a category is given an identifier of another system and it is taken away again", async ({ page }) => {
  await page.goto("/admin/courses");
  await page.getByRole("navigation", { name: t("admin.courses.tree") }).getByRole("link").first().click();
  await expect(page).toHaveURL(/category=/);
  const category = new URL(page.url()).searchParams.get("category")!;
  const address = `/api/v1/courses/categories/${category}/references/e2e`;
  try {
    // The page is opened on its own and fully loaded before anything is typed in it.
    await page.goto(`/admin/courses/categories/${category}`);
    await page.waitForLoadState("networkidle");
    await page.getByRole("textbox", { name: t("admin.references.system") }).fill("e2e");
    await expect(page.getByRole("textbox", { name: t("admin.references.system") })).toHaveValue("e2e");
    await page.getByRole("textbox", { name: t("admin.references.id") }).fill(`e2e-${category.slice(0, 8)}`);
    await page.getByRole("button", { name: t("admin.references.give") }).click();
    const row = page.getByRole("list", { name: t("admin.references.title") }).getByRole("listitem").filter({ hasText: `e2e-${category.slice(0, 8)}` });
    await expect(row).toBeVisible();
    await row.getByRole("button", { name: t("admin.references.remove") }).click();
    await expect(row).toBeHidden();
  } finally {
    await page.request.delete(address, { headers: { "X-Kampus": "1" } });
  }
});

test("a picture is chosen, framed and used in the profile, and taken away again", async ({ page }) => {
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string };
  // An account with a picture of its own keeps it: the picture is framed and the frame put away.
  const had = (await page.request.get(`/api/v1/users/accounts/${me.id}/picture`)).ok();
  // The smallest image a browser draws: one pixel.
  const pixel = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
  try {
    await page.goto("/account");
    await expect(page.getByRole("heading", { name: t("files.picture.title") })).toBeVisible();
    await page.locator('input[type="file"][accept^="image/png"]').setInputFiles({ name: "me.png", mimeType: "image/png", buffer: pixel });
    const dialog = page.getByRole("dialog", { name: t("files.picture.frame") });
    await expect(dialog.getByRole("img", { name: t("files.picture.window") })).toBeVisible();
    await dialog.getByRole("img", { name: t("files.picture.window") }).press("ArrowLeft");
    if (had) {
      await dialog.getByRole("button", { name: t("action.cancel") }).click();
      await expect(dialog).toBeHidden();
      return;
    }
    await dialog.getByRole("button", { name: t("files.picture.use") }).click();
    await expect(dialog).toBeHidden();
    await expect.poll(async () => (await page.request.get(`/api/v1/users/accounts/${me.id}/picture`)).ok()).toBe(true);
    await expect(page.getByRole("img", { name: t("files.picture.yours") })).toBeVisible();
    await page.getByRole("button", { name: t("files.picture.remove") }).click();
    await expect.poll(async () => (await page.request.get(`/api/v1/users/accounts/${me.id}/picture`)).ok()).toBe(false);
  } finally {
    if (!had && (await page.request.get(`/api/v1/users/accounts/${me.id}/picture`)).ok()) await page.request.delete("/api/v1/users/me/picture", { headers: { "X-Kampus": "1" } });
  }
});

test("a section and a page are added to a course, edited, copied, put in the bin and restored, and the course is left as it was", async ({ page }) => {
  test.setTimeout(90_000);
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  await page.waitForLoadState("networkidle");
  const editor = page.getByRole("link", { name: t("builder.open") });
  test.skip(!(await editor.isVisible()), "the account does not build this course");
  await editor.click();
  await expect(page.getByRole("heading", { level: 1, name: t("builder.title") })).toBeVisible();
  const course = page.url().split("/courses/")[1]!.split("/")[0]!;
  type Listed = { readonly id: string; readonly title: string | null; readonly version: number };
  const listed = async () => ((await (await page.request.get(`/api/v1/courses/courses/${course}/sections`)).json()) as Listed[]);
  // What the course held before, so whatever the test adds is taken away, even when it stops half way.
  const before = new Set((await listed()).map((s) => s.id));
  const made: string[] = [];
  let section: string | null = null;
  const title = `E2E section ${Date.now().toString(36)}`;
  try {
    await page.getByRole("button", { name: t("builder.section.add") }).first().click();
    const naming = page.getByRole("dialog", { name: t("builder.section.add") });
    await naming.getByRole("textbox", { name: t("builder.section.title") }).fill(title);
    await expect(naming.getByRole("button", { name: t("builder.section.create") })).toBeEnabled();
    await naming.getByRole("button", { name: t("builder.section.create") }).click();
    await expect(naming).toBeHidden();
    const card = page.getByRole("region", { name: title, exact: true });
    await expect(card).toBeVisible({ timeout: 10_000 });
    await expect.poll(async () => (await listed()).some((s) => s.title === title)).toBe(true);
    section = (await listed()).find((s) => s.title === title)!.id;

    await card.getByRole("button", { name: t("builder.add") }).click();
    await page.getByRole("dialog", { name: t("builder.add") }).getByRole("button", { name: new RegExp(t("activities.page.type")) }).click();
    const dialog = page.getByRole("dialog", { name: new RegExp(t("builder.module.edit", { name: "" }).trim().slice(0, 6)) });
    await dialog.getByRole("textbox", { name: t("builder.module.title") }).fill("E2E page");
    await dialog.getByRole("button", { name: t("builder.module.save") }).click();
    await expect(dialog).toBeHidden();
    const list = card.getByRole("list", { name: t("builder.modules.of", { name: title }) });
    await expect(list.getByText("E2E page")).toBeVisible();
    const modules = async () => ((await (await page.request.get(`/api/v1/activities/sections/${section}/course-modules`)).json()) as { readonly id: string }[]).map((m) => m.id);
    made.push(...(await modules()));

    // Access: only from a date on, and listed meanwhile.
    await list.getByRole("button", { name: `${t("builder.edit")}: E2E page` }).click();
    const access = page.getByRole("dialog", { name: t("builder.module.edit", { name: "E2E page" }) });
    await access.getByRole("tab", { name: t("builder.module.access") }).click();
    await access.getByRole("radio", { name: t("conditions.all") }).check();
    await access.getByLabel(t("conditions.date.from")).fill("2030-01-01T09:00");
    await access.getByRole("button", { name: t("builder.module.save") }).click();
    await expect(access).toBeHidden();
    const page_ = (await modules())[0]!;
    await expect
      .poll(async () => ((await (await page.request.get(`/api/v1/activities/course-modules/${page_}/conditions`)).json()) as { readonly tree: { readonly children?: readonly { readonly kind?: string }[] } }).tree.children?.[0]?.kind)
      .toBe("activities.date");

    // Each change is waited for in the API and on the page before the next one, since every change reads the page again.
    await list.getByRole("button", { name: `${t("builder.copy")}: E2E page` }).click();
    await expect.poll(async () => (await modules()).length).toBe(2);
    await expect(list.getByText("E2E page")).toHaveCount(2);
    made.push(...(await modules()).filter((id) => !made.includes(id)));
    const remove = list.getByRole("button", { name: `${t("builder.delete")}: E2E page` }).last();
    await expect(remove).toBeEnabled();
    await remove.click();
    await expect.poll(async () => (await modules()).length).toBe(1);
    await expect(list.getByText("E2E page")).toHaveCount(1);
    const bin = page.getByRole("region", { name: t("builder.bin") });
    const restore = bin.getByRole("listitem").filter({ hasText: "E2E page" }).first().getByRole("button", { name: t("builder.restore") });
    await expect(restore).toBeEnabled();
    await restore.click();
    await expect.poll(async () => (await modules()).length).toBe(2);
    await expect(list.getByText("E2E page")).toHaveCount(2);
  } finally {
    for (const added of (await listed()).filter((s) => !before.has(s.id))) {
      const modules = (await (await page.request.get(`/api/v1/activities/sections/${added.id}/course-modules`)).json()) as { readonly id: string }[];
      // Each course module the test made goes to the bin and is removed from it for good.
      for (const module of modules.map((m) => m.id)) await page.request.delete(`/api/v1/activities/course-modules/${module}`, { headers: { "X-Kampus": "1" } });
      for (const module of made) await page.request.delete(`/api/v1/activities/course-modules/${module}/bin`, { headers: { "X-Kampus": "1" } });
      await page.request.delete(`/api/v1/courses/sections/${added.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${added.version}"` } });
    }
    expect(section === null || !(await listed()).some((s) => s.id === section), "the section added is taken away").toBe(true);
  }
});

test("a way in by hand is added, a person enrolled, changed and put in a group, and everything is taken away again", async ({ page }) => {
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly username: string };
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  await page.waitForLoadState("networkidle");
  const link = page.getByRole("link", { name: t("participants.open") });
  test.skip(!(await link.isVisible()), "the account does not manage the participants of this course");
  const course = page.url().split("/courses/")[1]!;
  const stamp = Date.now().toString(36);
  type Instance = { readonly id: string; readonly name: string; readonly expiry_action: string; readonly version: number };
  const instances = async () => ((await (await page.request.get(`/api/v1/enrol/courses/${course}/enrolment-instances`)).json()) as Instance[]);
  const mine = async () => ((await (await page.request.get(`/api/v1/enrol/courses/${course}/participants`)).json()) as { readonly id: string; readonly account: string; readonly instance: string; readonly status: string; readonly version: number }[]);
  const groups = async () => ((await (await page.request.get(`/api/v1/courses/courses/${course}/groups`)).json()) as { readonly id: string; readonly name: string; readonly version: number }[]);
  const before = new Set((await instances()).map((i) => i.id));
  try {
    await page.goto(`/courses/${course}/participants?tab=methods`);
    await page.getByRole("button", { name: t("participants.method.add") }).click();
    const way = page.getByRole("dialog", { name: t("participants.method.add") });
    await way.getByRole("textbox", { name: t("participants.method.name") }).fill(`E2E way ${stamp}`);
    await way.getByRole("combobox", { name: t("participants.method.expiry") }).click();
    await page.getByRole("option", { name: t("participants.method.expiry.keep_without_role") }).click();
    await expect(way.getByText(t("participants.method.expiry.keep_without_role.hint"))).toBeVisible();
    await expectAccessible(page);
    await way.getByRole("button", { name: t("participants.method.create") }).click();
    await expect(way).toBeHidden();
    await expect.poll(async () => (await instances()).some((i) => i.name === `E2E way ${stamp}`)).toBe(true);
    const added = (await instances()).find((i) => i.name === `E2E way ${stamp}`)!;
    expect(added.expiry_action, "what happens when an enrolment ends is kept").toBe("keep_without_role");

    await page.goto(`/courses/${course}/participants`);
    await page.waitForLoadState("networkidle");
    await page.getByRole("button", { name: t("participants.enrol") }).click();
    const enrol = page.getByRole("dialog", { name: t("participants.enrol") });
    await enrol.getByRole("combobox", { name: t("participants.enrol.through") }).click();
    await page.getByRole("option", { name: `E2E way ${stamp}` }).click();
    await enrol.getByRole("searchbox", { name: t("participants.enrol.find") }).fill(me.username);
    await enrol.getByRole("button", { name: new RegExp(me.username) }).first().click();
    await enrol.getByRole("button", { name: t("participants.enrol.do", { n: 1 }) }).click();
    await expect(enrol).toBeHidden();
    await expect.poll(async () => (await mine()).some((p) => p.instance === added.id && p.account === me.id)).toBe(true);

    await page.goto(`/courses/${course}/participants?tab=groups`);
    await page.getByRole("button", { name: t("participants.groups.add") }).click();
    const naming = page.getByRole("dialog", { name: t("participants.groups.add") });
    await naming.getByRole("textbox", { name: t("participants.groups.name") }).fill(`E2E group ${stamp}`);
    await naming.getByRole("button", { name: t("participants.groups.create") }).click();
    await expect(page.getByRole("heading", { name: `E2E group ${stamp}` })).toBeVisible();
    await expect.poll(async () => (await groups()).some((g) => g.name === `E2E group ${stamp}`)).toBe(true);
  } finally {
    // Only what this test made is taken away: other tests may have ways in of their own in the course meanwhile.
    const made = new Set((await instances()).filter((i) => !before.has(i.id) && i.name === `E2E way ${stamp}`).map((i) => i.id));
    for (const p of await mine()) {
      if (made.has(p.instance)) await page.request.delete(`/api/v1/enrol/enrolments/${p.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${p.version}"` } });
    }
    for (const i of await instances()) {
      if (made.has(i.id)) await page.request.delete(`/api/v1/enrol/enrolment-instances/${i.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${i.version}"` } });
    }
    for (const g of await groups()) {
      if (g.name === `E2E group ${stamp}`) await page.request.delete(`/api/v1/courses/groups/${g.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${g.version}"` } });
    }
    expect((await instances()).some((i) => i.name === `E2E way ${stamp}`), "the way in added is taken away").toBe(false);
  }
});

test("a grade record is added by hand, a grade written in the report, and the record deleted with its grades", async ({ page }) => {
  // Every wait is bounded well under the time of the test, so what the test made is always taken away.
  test.setTimeout(120_000);
  const soon = { timeout: 12_000 };
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly campus: string };
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  await page.waitForLoadState("networkidle");
  const link = page.getByRole("link", { name: t("grades.open") });
  test.skip(!(await link.isVisible()), "the account does not grade this course");
  const course = page.url().split("/courses/")[1]!;
  const title = `E2E record ${Date.now().toString(36)}`;
  type Tree = { readonly records: readonly { readonly id: string; readonly title: string; readonly version: number }[] };
  const records = async () => ((await (await page.request.get(`/api/v1/records/courses/${course}/records`)).json()) as Tree).records;
  // Somebody to grade: the account itself, enrolled for the test through a way in of its own, so no other test that
  // takes its own ways in away takes this one.
  let way: { readonly id: string; readonly version: number } | null = null;
  {
    const roles = (await (await page.request.get(`/api/v1/access/scopes/${me.campus}/roles`)).json()) as { readonly id: string; readonly short_name: string }[];
    const made = await page.request.post(`/api/v1/enrol/courses/${course}/enrolment-instances`, { headers: { "X-Kampus": "1" }, data: { method: "manual", name: `E2E grading ${title}`, role: roles.find((r) => r.short_name === "learner")!.id } });
    way = (await made.json()) as { readonly id: string; readonly version: number };
    await page.request.post(`/api/v1/enrol/enrolment-instances/${way.id}/enrolments`, { headers: { "X-Kampus": "1" }, data: { accounts: [me.id] } });
  }
  try {
    await page.goto(`/courses/${course}/grades?tab=setup`, soon);
    await page.getByRole("button", { name: t("grades.setup.record.add") }).click(soon);
    const dialog = page.getByRole("dialog", { name: t("grades.setup.record.add") });
    await dialog.getByRole("textbox", { name: t("grades.setup.title") }).fill(title, soon);
    await dialog.getByRole("textbox", { name: t("grades.setup.max") }).fill("10", soon);
    await dialog.getByRole("button", { name: t("participants.save") }).click(soon);
    await expect(dialog).toBeHidden(soon);
    await expect.poll(async () => (await records()).some((r) => r.title === title), soon).toBe(true);
    const record = (await records()).find((r) => r.title === title)!;

    await page.goto(`/courses/${course}/grades`, soon);
    await expect(page.getByRole("columnheader", { name: title })).toBeVisible(soon);
    await page.getByRole("button", { name: new RegExp(`${title}$`) }).first().click(soon);
    await page.keyboard.type("7");
    await page.keyboard.press("Enter");
    // The report of the server lists the people with grades: the one written is there, with a 7 in the record.
    const graded = async () => ((await (await page.request.get(`/api/v1/records/courses/${course}/grader-report?limit=200`)).json()) as { readonly rows: readonly { readonly grades: readonly { readonly record: string; readonly final: string | null }[] }[] }).rows;
    await expect.poll(async () => (await graded()).some((row) => row.grades.some((g) => g.record === record.id && /^7(\.0+)?$/.test(g.final ?? ""))), soon).toBe(true);
  } finally {
    for (const r of (await records()).filter((x) => x.title === title)) await page.request.delete(`/api/v1/records/records/${r.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${r.version}"` } });
    if (way) {
      const fresh = (await (await page.request.get(`/api/v1/enrol/enrolment-instances/${way.id}`)).json()) as { readonly version: number };
      await page.request.delete(`/api/v1/enrol/enrolment-instances/${way.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${fresh.version}"` } });
    }
    expect((await records()).some((r) => r.title === title), "the record added is deleted").toBe(false);
  }
});

test("a criterion is added to what completes a course and saved, and the course is left as it was", async ({ page }) => {
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  await page.waitForLoadState("networkidle");
  test.skip(!(await page.getByRole("link", { name: t("tracking.open.page") }).isVisible()), "the account does not follow this course");
  const course = page.url().split("/courses/")[1]!;
  const url = `/api/v1/progress/courses/${course}/criteria`;
  type Criteria = { readonly aggregation: string; readonly final: boolean; readonly criteria: readonly { readonly kind: string; readonly on_or_after?: string }[] };
  const read = async () => (await (await page.request.get(url)).json()) as Criteria;
  test.setTimeout(90_000);
  const soon = { timeout: 12_000 };
  const before = await read();
  // A day that changes nobody's completion: always met when every criterion must hold, never met otherwise.
  const date = before.aggregation === "all" && before.criteria.length ? "2000-01-15" : "2030-01-15";
  try {
    await page.goto(`/courses/${course}/progress?tab=criteria`, soon);
    await page.getByRole("button", { name: t("tracking.criteria.add") }).click(soon);
    const dialog = page.getByRole("dialog", { name: t("tracking.criteria.add") });
    await dialog.getByRole("combobox", { name: t("tracking.criteria.kind") }).click(soon);
    await page.getByRole("option", { name: t("tracking.kind.date") }).click(soon);
    await dialog.getByLabel(t("tracking.field.date")).fill(date, soon);
    await dialog.getByRole("button", { name: t("tracking.criteria.add.one"), exact: true }).click(soon);
    await expect(dialog).toBeHidden(soon);
    // The save of the browser is waited for, so the criteria are never put back before it lands.
    const saved = page.waitForResponse((answer) => answer.url().endsWith(`/progress/courses/${course}/criteria`) && answer.request().method() === "PUT", soon);
    await page.getByRole("button", { name: t("tracking.criteria.save"), exact: true }).click(soon);
    expect((await saved).ok(), "the criteria are saved").toBe(true);
    expect((await read()).criteria.some((c) => c.kind === "date" && Boolean(c.on_or_after?.startsWith(date)))).toBe(true);
  } finally {
    await page.request.put(url, { headers: { "X-Kampus": "1" }, data: before });
    expect(await read(), "the criteria are put back").toEqual(before);
  }
});

test("a teacher decides the state of a person in an activity and removes the decision, and the person marks it done and takes the mark back", async ({ page }) => {
  // Every wait is bounded well under the time of the test, so what the test made is always taken away.
  test.setTimeout(180_000);
  const soon = { timeout: 12_000 };
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly campus: string };
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  await page.waitForLoadState("networkidle");
  test.skip(!(await page.getByRole("link", { name: t("tracking.open.page") }).isVisible()), "the account does not follow this course");
  const course = page.url().split("/courses/")[1]!;
  const sections = (await (await page.request.get(`/api/v1/courses/courses/${course}/sections`)).json()) as { readonly id: string }[];
  test.skip(!sections.length, "the course has no section");
  const stamp = Date.now().toString(36);
  let activity: { readonly id: string; readonly title: string } | null = null;
  let way: { readonly id: string } | null = null;
  try {
    // An activity of its own that the person marks done, so no activity of the course is touched.
    const made = await page.request.post(`/api/v1/activities/sections/${sections[0]!.id}/course-modules`, { headers: { "X-Kampus": "1" }, data: { type: "activities.page", title: `E2E progress ${stamp}`, settings: { content: "E2E" } } });
    expect(made.ok(), "the activity of the test is made").toBe(true);
    activity = (await made.json()) as { readonly id: string; readonly title: string };
    await page.request.put(`/api/v1/progress/course-modules/${activity.id}/rules`, { headers: { "X-Kampus": "1" }, data: { kinds: ["manual"] } });
    // The account itself is the person followed, enrolled for the test through a way in of its own, so no other test
    // that takes its own ways in away takes this one.
    {
      const roles = (await (await page.request.get(`/api/v1/access/scopes/${me.campus}/roles`)).json()) as { readonly id: string; readonly short_name: string }[];
      const opened = await page.request.post(`/api/v1/enrol/courses/${course}/enrolment-instances`, { headers: { "X-Kampus": "1" }, data: { method: "manual", name: `E2E progress ${stamp}`, role: roles.find((r) => r.short_name === "learner")!.id } });
      way = (await opened.json()) as { readonly id: string };
      await page.request.post(`/api/v1/enrol/enrolment-instances/${way.id}/enrolments`, { headers: { "X-Kampus": "1" }, data: { accounts: [me.id] } });
    }
    const state = async () => (await (await page.request.get(`/api/v1/progress/course-modules/${activity!.id}/states/${me.id}`)).json()) as { readonly state: string; readonly source: string };
    const participants = (await (await page.request.get(`/api/v1/enrol/courses/${course}/participants`)).json()) as { readonly account: string; readonly name: string }[];
    const name = participants.find((p) => p.account === me.id)!.name;
    const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const cell = page.getByRole("button", { name: new RegExp(`^${escape(name)} \\S+ ${escape(activity.title)}: `) });

    await page.goto(`/courses/${course}/progress`, soon);
    await cell.click(soon);
    await page.getByRole("menuitem", { name: t("tracking.decide.as", { state: t("state.done") }) }).click(soon);
    const dialog = page.getByRole("dialog", { name: t("tracking.decide.title") });
    await dialog.getByRole("textbox", { name: t("tracking.decide.reason") }).fill("Checked in class", soon);
    await dialog.getByRole("button", { name: t("tracking.decide.save"), exact: true }).click(soon);
    await expect(dialog).toBeHidden(soon);
    await expect.poll(async () => (await state()).source, soon).toBe("exception");
    expect((await state()).state).toBe("done");

    await page.reload(soon);
    await cell.click(soon);
    await page.getByRole("menuitem", { name: t("tracking.decide.clear") }).click(soon);
    await expect.poll(async () => (await state()).source, soon).toBe("automatic");
    expect((await state()).state, "the rules count again: nothing was marked").not.toBe("done");

    await page.goto(`/courses/${course}`, soon);
    await page.getByRole("button", { name: t("course.mark.for", { name: activity.title }) }).click(soon);
    await expect.poll(async () => (await state()).state, soon).toBe("done");
    await page.getByRole("button", { name: t("course.mark.undo", { name: activity.title }) }).click(soon);
    await expect.poll(async () => (await state()).state, soon).not.toBe("done");
  } finally {
    if (activity) {
      await page.request.delete(`/api/v1/activities/course-modules/${activity.id}`, { headers: { "X-Kampus": "1" } });
      await page.request.delete(`/api/v1/activities/course-modules/${activity.id}/bin`, { headers: { "X-Kampus": "1" } });
    }
    if (way) {
      const fresh = (await (await page.request.get(`/api/v1/enrol/enrolment-instances/${way.id}`)).json()) as { readonly version: number };
      await page.request.delete(`/api/v1/enrol/enrolment-instances/${way.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${fresh.version}"` } });
    }
  }
});

test("a home template is added empty, given a category as audience, counted, previewed and deleted", async ({ page }) => {
  // Every wait is bounded well under the time of the test, so what the test made is always taken away.
  test.setTimeout(120_000);
  const soon = { timeout: 12_000 };
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly id: string; readonly campus: string };
  const name = `E2E template ${Date.now().toString(36)}`;
  type Listed = { readonly items: readonly { readonly id: string; readonly labels: Readonly<Record<string, string>> }[] };
  const listed = async () => ((await (await page.request.get(`/api/v1/customise/scopes/${me.campus}/templates?page_kind=customise.dashboard`)).json()) as Listed).items.filter((x) => Object.values(x.labels).includes(name));
  try {
    await page.goto("/admin/appearance/templates", soon);
    await page.getByRole("button", { name: t("admin.templates.add") }).click(soon);
    const dialog = page.getByRole("dialog", { name: t("admin.templates.add") });
    await dialog.getByRole("textbox", { name: t("admin.templates.name") }).fill(name, soon);
    await dialog.getByRole("combobox", { name: t("admin.templates.start") }).click(soon);
    await page.getByRole("option", { name: t("admin.templates.start.empty") }).click(soon);
    await dialog.getByRole("button", { name: t("admin.templates.add.one"), exact: true }).click(soon);
    await expect(dialog).toBeHidden(soon);
    await expect.poll(async () => (await listed()).length, soon).toBe(1);
    const template = (await listed())[0]!;

    await page.getByRole("link", { name }).click(soon);
    await expect(page.getByRole("heading", { level: 1, name })).toBeVisible(soon);
    await page.getByRole("tab", { name: t("admin.templates.tab.audience") }).click(soon);
    const places = page.getByRole("combobox", { name: t("admin.templates.audience.places.field") });
    await places.click(soon);
    await page.getByRole("option").first().click(soon);
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: t("admin.templates.save"), exact: true }).click(soon);
    await expect
      .poll(async () => ((await (await page.request.get(`/api/v1/customise/templates/${template.id}`)).json()) as { readonly audiences: { readonly places: readonly unknown[] } }).audiences.places.length, soon)
      .toBe(1);

    await page.getByRole("tab", { name: t("admin.templates.tab.apply") }).click(soon);
    await expect(page.getByText(new RegExp(t("admin.templates.reach")))).toBeVisible(soon);
    await page.goto(`/admin/appearance/templates/${template.id}/preview?for=${me.id}`, soon);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible(soon);
  } finally {
    for (const x of await listed()) await page.request.delete(`/api/v1/customise/templates/${x.id}`, { headers: { "X-Kampus": "1" } });
    expect(await listed(), "the template added is deleted").toEqual([]);
  }
});

test("a saved search is added to the catalogue of the campus, offered in the catalogue, applied and deleted", async ({ page }) => {
  // Every wait is bounded well under the time of the test, so what the test made is always taken away.
  test.setTimeout(120_000);
  const soon = { timeout: 12_000 };
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string };
  const name = `E2E search ${Date.now().toString(36)}`;
  type Saved = { readonly id: string; readonly version: number; readonly labels: Readonly<Record<string, string>> };
  const saved = async () => ((await (await page.request.get(`/api/v1/courses/campuses/${me.campus}/saved-searches`)).json()) as Saved[]).filter((s) => Object.values(s.labels).includes(name));
  try {
    await page.goto("/admin/appearance/catalogue", soon);
    await expect(page.getByRole("heading", { level: 1, name: t("admin.page.catalogue") })).toBeVisible(soon);
    await page.getByRole("button", { name: t("admin.catalogue.searches.add") }).click(soon);
    const dialog = page.getByRole("dialog", { name: t("admin.catalogue.searches.add") });
    await dialog.getByRole("textbox", { name: t("admin.templates.name") }).fill(name, soon);
    await dialog.getByRole("textbox", { name: t("admin.catalogue.searches.q") }).fill("calculus", soon);
    await dialog.getByRole("button", { name: t("admin.templates.add.one"), exact: true }).click(soon);
    await expect(dialog).toBeHidden(soon);
    await expect.poll(async () => (await saved()).length, soon).toBe(1);

    await page.goto("/courses", soon);
    const offered = page.getByRole("group", { name: t("catalogue.searches") }).getByRole("button", { name });
    await offered.click(soon);
    await expect(page).toHaveURL(/search=/, soon);
    await expect(page.getByRole("heading", { name: /Calculus/ }).first()).toBeVisible(soon);
  } finally {
    for (const s of await saved()) await page.request.delete(`/api/v1/courses/saved-searches/${s.id}`, { headers: { "X-Kampus": "1", "If-Match": `"${s.version}"` } });
    expect(await saved(), "the saved search added is deleted").toEqual([]);
  }
});

test("an entry is added to the calendar, changed and deleted, and a calendar address is created and revoked", async ({ page }) => {
  // Every wait is bounded well under the time of the test, so what the test made is always taken away.
  test.setTimeout(120_000);
  const soon = { timeout: 12_000 };
  const title = `E2E entry ${Date.now().toString(36)}`;
  const feed = `E2E feed ${Date.now().toString(36)}`;
  const around = `from=${encodeURIComponent(new Date(Date.now() - 2 * 864e5).toISOString())}&to=${encodeURIComponent(new Date(Date.now() + 40 * 864e5).toISOString())}`;
  type Item = { readonly entry: string | null; readonly title: string };
  type Feed = { readonly id: string; readonly name: string; readonly revoked_at: string | null };
  const entries = async () => ((await (await page.request.get(`/api/v1/calendar/entries?${around}`)).json()) as Item[]).filter((i) => i.title.startsWith(title));
  const feeds = async () => ((await (await page.request.get("/api/v1/calendar/feeds")).json()) as Feed[]).filter((f) => f.name === feed && !f.revoked_at);
  try {
    await page.goto("/calendar", soon);
    await expect(page.getByRole("heading", { level: 1, name: t("nav.calendar") })).toBeVisible(soon);
    await page.getByRole("button", { name: t("calendar.entry.add"), exact: true }).click(soon);
    const adding = page.getByRole("dialog", { name: t("calendar.entry.add") });
    await adding.getByRole("textbox", { name: t("calendar.entry.title") }).fill(title, soon);
    await adding.getByRole("button", { name: t("calendar.entry.save") }).click(soon);
    await expect(adding).toBeHidden(soon);
    await expect.poll(async () => (await entries()).length, soon).toBe(1);

    await page.goto("/calendar?view=agenda", soon);
    await page.getByRole("button", { name: new RegExp(title) }).click(soon);
    await page.getByRole("dialog", { name: title }).getByRole("button", { name: t("calendar.entry.change") }).click(soon);
    const changing = page.getByRole("dialog", { name: t("calendar.entry.change") });
    await changing.getByRole("textbox", { name: t("calendar.entry.title") }).fill(`${title} changed`, soon);
    await changing.getByRole("switch", { name: t("calendar.entry.allday") }).check(soon);
    await changing.getByRole("button", { name: t("calendar.entry.save") }).click(soon);
    await expect(changing).toBeHidden(soon);

    // Added late in the evening it ends the next day, so as a whole day it shows on both.
    await page.getByRole("button", { name: new RegExp(`${title} changed`) }).first().click(soon);
    await page.getByRole("dialog", { name: `${title} changed` }).getByRole("button", { name: t("calendar.entry.delete") }).click(soon);
    await page.getByRole("dialog", { name: t("calendar.entry.delete") }).getByRole("button", { name: t("calendar.entry.delete") }).click(soon);
    await expect.poll(async () => (await entries()).length, soon).toBe(0);

    await page.getByRole("button", { name: t("calendar.feeds.add") }).click(soon);
    const naming = page.getByRole("dialog", { name: t("calendar.feeds.add") });
    await naming.getByRole("textbox", { name: t("calendar.feeds.name") }).fill(feed, soon);
    await naming.getByRole("button", { name: t("calendar.feeds.add") }).click(soon);
    const address = page.getByRole("dialog", { name: t("calendar.feeds.address") });
    await expect(address.getByRole("textbox", { name: t("calendar.feeds.address") })).toHaveValue(/\/api\/v1\/calendar\/feed\/[0-9a-f]+\.ics$/, soon);
    await address.getByRole("button", { name: t("calendar.feeds.done") }).click(soon);
    await page.getByRole("button", { name: t("calendar.feeds.revoke.of", { name: feed }) }).click(soon);
    await page.getByRole("dialog", { name: t("calendar.feeds.revoke") }).getByRole("button", { name: t("calendar.feeds.revoke") }).click(soon);
    await expect.poll(async () => (await feeds()).length, soon).toBe(0);
  } finally {
    for (const item of await entries()) if (item.entry) await page.request.delete(`/api/v1/calendar/entries/${item.entry}`, { headers: { "X-Kampus": "1" } });
    for (const made of await feeds()) await page.request.delete(`/api/v1/calendar/feeds/${made.id}`, { headers: { "X-Kampus": "1" } });
    expect(await entries(), "the entry added is deleted").toEqual([]);
    expect(await feeds(), "the address created is revoked").toEqual([]);
  }
});

test("one occurrence of an entry that repeats is left out of the calendar and put back", async ({ page }) => {
  test.setTimeout(120_000);
  const soon = { timeout: 12_000 };
  const title = `E2E repeats ${Date.now().toString(36)}`;
  const starts = new Date(Date.now() + 864e5);
  starts.setMinutes(0, 0, 0);
  const made = await page.request.post("/api/v1/calendar/entries", {
    headers: { "X-Kampus": "1" },
    data: { title, starts_at: starts.toISOString(), ends_at: new Date(starts.getTime() + 36e5).toISOString(), time_zone: "UTC", recurrence: "FREQ=DAILY;COUNT=3" },
  });
  expect(made.status()).toBe(201);
  const entry = ((await made.json()) as { readonly id: string }).id;
  try {
    await page.goto("/calendar?view=agenda", soon);
    const shown = page.getByRole("button", { name: new RegExp(title) });
    await expect(shown).toHaveCount(3, soon);
    await shown.first().click(soon);
    await page.getByRole("dialog", { name: title }).getByRole("button", { name: t("calendar.occurrence.cancel") }).click(soon);
    await expect(shown).toHaveCount(2, soon);
    await page.getByRole("alert").getByRole("button", { name: t("calendar.occurrence.restore") }).click(soon);
    await expect(shown).toHaveCount(3, soon);
  } finally {
    const gone = await page.request.delete(`/api/v1/calendar/entries/${entry}`, { headers: { "X-Kampus": "1" } });
    expect(gone.status(), "the entry made is deleted").toBe(204);
  }
});

test("the messages open, a new conversation looks for people by name, and the preferences offer notifications in this browser", async ({ page }) => {
  const soon = { timeout: 12_000 };
  await page.goto("/messages", soon);
  await expect(page.getByRole("heading", { level: 1, name: t("nav.messages") })).toBeVisible(soon);
  await page.getByRole("button", { name: t("messages.new"), exact: true }).click(soon);
  const dialog = page.getByRole("dialog", { name: t("messages.new") });
  await dialog.getByRole("textbox", { name: t("messages.new.find") }).fill(`nobody-${Date.now().toString(36)}`, soon);
  await expect(dialog.getByRole("status")).toHaveText(t("messages.new.nobody"), soon);
  await expect(dialog.getByRole("button", { name: t("messages.new.open") })).toBeDisabled();
  await dialog.getByRole("button", { name: t("action.cancel") }).click(soon);
  await expect(dialog).toBeHidden(soon);

  await page.goto("/notifications/preferences", soon);
  await expect(page.getByRole("heading", { name: t("push.title") })).toBeVisible(soon);
});
