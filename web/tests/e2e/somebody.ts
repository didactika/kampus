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
 * People made for a test: invited by the campus, they accept from the email they receive, and leave for good when the
 * test ends. They need the mailbox of the installation (`KAMPUS_E2E_MAILBOX`).
 */

import { expect, test, type APIRequestContext, type Browser, type Page } from "@playwright/test";
import crypto from "node:crypto";

import { t } from "./support";

/** Where the emails of the installation are read, when it is given. */
export const MAILBOX = process.env["KAMPUS_E2E_MAILBOX"];
/** What every change says to the API. */
export const CHANGE = { "X-Kampus": "1" };
/** How long a step waits at most, well under the time of a test, so what it made is always taken away. */
export const SOON = { timeout: 15_000 };

/** Somebody made for a test. */
export interface Somebody {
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

/** Writes the credentials of somebody in the form of the sign-in and sends it. */
export async function giveCredentials(page: Page, email: string, password: string): Promise<void> {
  await page.getByRole("textbox", { name: t("signin.name") }).fill(email);
  await page.getByLabel(t("signin.password")).first().fill(password);
  await page.getByRole("button", { name: t("signin.submit") }).click();
}

/** Signs somebody in from the page of the sign-in, until they are at home. */
export async function signIn(page: Page, email: string, password: string): Promise<void> {
  await page.goto("/sign-in");
  await giveCredentials(page, email, password);
  await expect(page).toHaveURL(/\/$/, SOON);
}

/** Somebody invited by the campus who chooses a password from the email and signs in, in a browser of their own. */
export async function somebody(admin: Page, browser: Browser, campus: string, name: string): Promise<Somebody> {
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
export async function takeAway(admin: Page, id: string): Promise<void> {
  const asked = await admin.request.post("/api/v1/privacy/requests", { headers: CHANGE, data: { account: id, kind: "deletion", reason: "Made for a test" } });
  if (!asked.ok()) return;
  const { id: request } = (await asked.json()) as { readonly id: string };
  await admin.request.post(`/api/v1/privacy/requests/${request}/decision`, { headers: CHANGE, data: { approve: true, reason: null } });
}
