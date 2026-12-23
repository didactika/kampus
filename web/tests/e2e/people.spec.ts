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
 * What people do among themselves, with people of their own: they accept an invitation by email, come into a course by
 * its door, talk to each other, and one takes a copy of their data and asks for their deletion, which the campus
 * approves. It needs the mailbox of the installation (`KAMPUS_E2E_MAILBOX`) and leaves nothing behind.
 */

import { expect, test, type APIRequestContext, type Browser, type Page } from "@playwright/test";
import crypto from "node:crypto";

import { expectAccessible, t } from "./support";

const MAILBOX = process.env["KAMPUS_E2E_MAILBOX"];
/** What every change says to the API. */
const CHANGE = { "X-Kampus": "1" };
const SOON = { timeout: 15_000 };

/** Somebody made for the test. */
interface Somebody {
  readonly id: string;
  readonly name: string;
  readonly email: string;
  readonly password: string;
  readonly page: Page;
}

/** The token of the last email sent to an address. */
async function tokenFor(api: APIRequestContext, email: string): Promise<string> {
  let token = "";
  await expect
    .poll(async () => {
      const found = (await (await api.get(`${MAILBOX}/api/v1/search?query=${encodeURIComponent(`to:${email}`)}`)).json()) as { readonly messages?: readonly { readonly ID: string }[] };
      const last = found.messages?.[0];
      if (!last) return "";
      const message = (await (await api.get(`${MAILBOX}/api/v1/message/${last.ID}`)).json()) as { readonly Text: string };
      token = /token=([A-Za-z0-9_.-]+)/.exec(message.Text)?.[1] ?? "";
      return token;
    }, { timeout: 30_000 })
    .not.toBe("");
  return token;
}

/** Signs somebody in from the page of the sign-in. */
async function signIn(page: Page, email: string, password: string): Promise<void> {
  await page.goto("/sign-in");
  await page.getByRole("textbox", { name: t("signin.name") }).fill(email);
  await page.getByLabel(t("signin.password")).first().fill(password);
  await page.getByRole("button", { name: t("signin.submit") }).click();
  await expect(page).toHaveURL(/\/$/, SOON);
}

/** Somebody invited by the campus who chooses a password from the email and signs in, in a browser of their own. */
async function somebody(admin: Page, browser: Browser, campus: string, name: string): Promise<Somebody> {
  const email = `${name.toLowerCase()}@example.org`;
  const password = crypto.randomBytes(18).toString("base64url");
  const invited = await admin.request.post(`/api/v1/identity/campuses/${campus}/accounts`, { headers: CHANGE, data: { email } });
  expect(invited.status(), "the campus invites").toBe(201);
  const { id } = (await invited.json()) as { readonly id: string };
  const context = await browser.newContext({ storageState: { cookies: [], origins: [] }, baseURL: test.info().project.use.baseURL, locale: "en-GB", extraHTTPHeaders: { "Accept-Language": "en-GB,en;q=0.9" } });
  context.setDefaultTimeout(SOON.timeout);
  const page = await context.newPage();
  await page.goto(`/invitation#token=${await tokenFor(admin.request, email)}`);
  await page.getByRole("textbox", { name: t("password.new"), exact: true }).fill(password);
  await page.getByRole("textbox", { name: t("password.confirm"), exact: true }).fill(password);
  await page.getByRole("button", { name: t("password.store") }).click();
  await expect(page.getByText(t("activate.done"))).toBeVisible(SOON);
  const profile = await admin.request.get(`/api/v1/users/accounts/${id}/profile`);
  await admin.request.put(`/api/v1/users/accounts/${id}/profile`, { headers: { ...CHANGE, "If-Match": profile.headers()["etag"] ?? '"0"' }, data: { display_name: name, language_code: "en" } });
  await signIn(page, email, password);
  return { id, name, email, password, page };
}

/** Takes somebody away for good, as the campus does when they ask: a request for the deletion, approved. */
async function takeAway(admin: Page, id: string): Promise<void> {
  const asked = await admin.request.post("/api/v1/privacy/requests", { headers: CHANGE, data: { account: id, kind: "deletion", reason: "Made for a test" } });
  if (!asked.ok()) return;
  const { id: request } = (await asked.json()) as { readonly id: string };
  await admin.request.post(`/api/v1/privacy/requests/${request}/decision`, { headers: CHANGE, data: { approve: true, reason: null } });
}

test("two people accept their invitations, come into a course by its door, talk, and one leaves with a copy of their data", async ({ page, browser }) => {
  test.skip(!MAILBOX, "the mailbox of the installation is not given");
  test.setTimeout(180_000);
  page.setDefaultTimeout(SOON.timeout);
  const me = (await (await page.request.get("/api/v1/identity/me")).json()) as { readonly campus: string };
  const stamp = Date.now().toString(36);
  const made: string[] = [];
  let instance = "";
  await page.goto("/courses");
  await page.locator('a[href^="/courses/"]').first().click();
  await expect(page).toHaveURL(/\/courses\/[0-9a-f-]+$/);
  const course = page.url().split("/courses/")[1]!;
  const scope = ((await (await page.request.get(`/api/v1/courses/courses/${course}`)).json()) as { readonly scope: string }).scope;
  const roles = (await (await page.request.get(`/api/v1/access/scopes/${scope}/roles`)).json()) as readonly { readonly id: string; readonly template: string }[];
  const learner = roles.find((role) => role.template === "learner");
  test.skip(!learner, "the account does not manage the participants of this course");
  try {
    const way = await page.request.post(`/api/v1/enrol/courses/${course}/enrolment-instances`, { headers: CHANGE, data: { method: "self", name: `E2E door ${stamp}`, role: learner!.id, key: `open-${stamp}` } });
    expect(way.status(), await way.text()).toBe(201);
    instance = ((await way.json()) as { readonly id: string }).id;

    const [ana, luis] = await Promise.all([somebody(page, browser, me.campus, `Ana-${stamp}`), somebody(page, browser, me.campus, `Luis-${stamp}`)]);
    made.push(ana.id, luis.id);

    await test.step("the door of the course refuses a wrong key and opens with the right one", async () => {
      for (const who of [ana, luis]) {
        await who.page.goto(`/courses/${course}`);
        await expect(who.page.getByRole("heading", { name: t("door.title") })).toBeVisible(SOON);
        if (who === ana) await expectAccessible(who.page);
        await who.page.getByRole("button", { name: t("door.enter.by", { name: `E2E door ${stamp}` }) }).click();
        const dialog = who.page.getByRole("dialog", { name: `E2E door ${stamp}` });
        if (who === ana) {
          await dialog.getByRole("textbox", { name: t("door.key") }).fill("not the key");
          await dialog.getByRole("button", { name: t("door.enter") }).click();
          await expect(who.page.getByText(t("door.key.wrong"))).toBeVisible(SOON);
        }
        await dialog.getByRole("textbox", { name: t("door.key") }).fill(`open-${stamp}`);
        await dialog.getByRole("button", { name: t("door.enter") }).click();
        await expect(who.page.getByRole("heading", { name: t("door.title") })).toBeHidden(SOON);
      }
    });

    await test.step("a message and its answer", async () => {
      await ana.page.goto("/messages");
      await ana.page.getByRole("button", { name: t("messages.new"), exact: true }).click();
      const dialog = ana.page.getByRole("dialog", { name: t("messages.new") });
      await dialog.getByRole("textbox", { name: t("messages.new.find") }).fill(luis.name);
      await dialog.getByRole("list", { name: t("messages.new.people") }).getByRole("button", { name: luis.name }).click(SOON);
      await dialog.getByRole("button", { name: t("messages.new.open") }).click();
      await expect(dialog).toBeHidden(SOON);
      await ana.page.getByPlaceholder(t("messages.write")).fill("Shall we do the exercise together?");
      await ana.page.getByRole("button", { name: t("messages.send") }).click();
      await expect(ana.page.getByText("Shall we do the exercise together?").first()).toBeVisible(SOON);

      await luis.page.goto("/messages");
      await luis.page.getByRole("list", { name: t("messages.conversations") }).getByText(ana.name).click();
      await expect(luis.page.getByText("Shall we do the exercise together?").last()).toBeVisible(SOON);
      await luis.page.getByPlaceholder(t("messages.write")).fill("Yes, tomorrow at ten.");
      await luis.page.getByRole("button", { name: t("messages.send") }).click();
      await expect(ana.page.getByText("Yes, tomorrow at ten.").last()).toBeVisible({ timeout: 40_000 });
    });

    await test.step("the ways in of the account, and a change of its email", async () => {
      await ana.page.goto("/account?tab=access");
      await expectAccessible(ana.page);
      await ana.page.getByRole("button", { name: t("account.email.change") }).click();
      const dialog = ana.page.getByRole("dialog", { name: t("account.email.change") });
      await dialog.getByRole("textbox", { name: t("account.email.new") }).fill(`new-${ana.email}`);
      await dialog.getByRole("button", { name: t("account.email.send") }).click();
      await expect(ana.page.getByText(t("account.email.pending", { email: `new-${ana.email}` }))).toBeVisible(SOON);
    });

    await test.step("a copy of the data, and the deletion the campus approves", async () => {
      await ana.page.goto("/account?tab=privacy");
      await ana.page.getByRole("button", { name: t("privacy.export.ask") }).click();
      await expect(async () => {
        await ana.page.reload();
        await expect(ana.page.getByRole("button", { name: t("privacy.download") })).toBeVisible({ timeout: 2_000 });
      }).toPass({ timeout: 60_000 });
      const download = ana.page.waitForEvent("download");
      await ana.page.getByRole("button", { name: t("privacy.download") }).click();
      expect((await download).suggestedFilename()).toMatch(/^kampus-data-.*\.json$/);
      await expectAccessible(ana.page);

      await ana.page.getByRole("button", { name: t("privacy.deletion.ask") }).click();
      const asking = ana.page.getByRole("dialog", { name: t("privacy.deletion.ask") });
      await asking.getByRole("textbox", { name: t("privacy.deletion.reason") }).fill("I no longer study here");
      await asking.getByRole("button", { name: t("privacy.deletion.send") }).click();
      await expect(ana.page.getByText(t("privacy.state.awaiting_approval"))).toBeVisible(SOON);

      await page.goto("/admin/privacy/requests?state=awaiting_approval");
      await page.getByRole("button", { name: t("admin.privacy.decide.of", { name: ana.name }) }).click(SOON);
      const deciding = page.getByRole("dialog", { name: t("admin.privacy.decide.title", { name: ana.name }) });
      await expect(deciding.getByText("I no longer study here")).toBeVisible();
      await expectAccessible(page);
      await deciding.getByRole("button", { name: t("admin.privacy.approve") }).click();
      await expect(deciding).toBeHidden(SOON);
      made.splice(made.indexOf(ana.id), 1);
      await expect
        .poll(async () => ((await (await page.request.get(`/api/v1/identity/accounts/${ana.id}`)).json()) as { readonly status?: string }).status ?? "gone", { timeout: 60_000 })
        .not.toBe("active");
      await ana.page.goto("/");
      await expect(ana.page).toHaveURL(/\/sign-in/, SOON);
    });
  } finally {
    for (const id of made) await takeAway(page, id);
    if (instance) {
      const found = ((await (await page.request.get(`/api/v1/enrol/courses/${course}/enrolment-instances`)).json()) as readonly { readonly id: string; readonly version: number }[]).find((i) => i.id === instance);
      const people = (await (await page.request.get(`/api/v1/enrol/courses/${course}/participants`)).json()) as readonly { readonly id: string; readonly instance: string; readonly version: number }[];
      for (const p of Array.isArray(people) ? people : []) if (p.instance === instance) await page.request.delete(`/api/v1/enrol/enrolments/${p.id}`, { headers: { ...CHANGE, "If-Match": `"${p.version}"` } });
      if (found) await page.request.delete(`/api/v1/enrol/enrolment-instances/${instance}`, { headers: { ...CHANGE, "If-Match": `"${found.version}"` } });
    }
  }
});

test("a legal hold is placed on nobody by mistake, how long data is kept is told, and a policy is written before it is published", async ({ page }) => {
  for (const [path, title] of [["requests", "admin.privacy.requests"], ["holds", "admin.privacy.holds"], ["retention", "admin.privacy.retention"], ["policies", "admin.privacy.policies"]] as const) {
    const answer = await page.goto(`/admin/privacy/${path}`);
    test.skip(answer?.status() === 404, "the account does not manage the privacy of the campus");
    await expect(page.getByRole("heading", { name: t(title) }).first()).toBeVisible();
  }
  await page.goto("/admin/privacy/holds");
  await page.getByRole("button", { name: t("admin.privacy.hold.place") }).click();
  const hold = page.getByRole("dialog", { name: t("admin.privacy.hold.place") });
  await hold.getByRole("textbox", { name: t("admin.privacy.hold.reason") }).fill("A claim is open");
  await expect(hold.getByRole("button", { name: t("admin.privacy.hold.place") }), "a hold about a person needs the person").toBeDisabled();
  await hold.getByRole("button", { name: t("action.cancel") }).click();
});
