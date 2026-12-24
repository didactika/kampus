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
 * People made for a test, each in a browser of their own, and the mailbox of the installation, where their emails are
 * read.
 */

import { expect, type APIRequestContext, type Browser, type Page, test } from "@playwright/test";
import crypto from "node:crypto";

import { change, read, self, settling, SOON, t } from "./support";

/** The address of the mailbox of the installation, when the tests are given one. */
export const MAILBOX = process.env["KAMPUS_E2E_MAILBOX"];

/** Somebody made for a test. */
export interface Somebody {
  readonly id: string;
  readonly name: string;
  readonly email: string;
  readonly password: string;
  /** Their own browser, already signed in. */
  readonly page: Page;
}

/** The token of the last email sent to an address, other than one already read. */
export async function tokenFor(api: APIRequestContext, email: string, but = ""): Promise<string> {
  let token = "";
  await expect
    .poll(async () => {
      const found = (await (await api.get(`${MAILBOX}/api/v1/search?query=${encodeURIComponent(`to:${email}`)}`)).json()) as { readonly messages?: readonly { readonly ID: string }[] };
      const last = found.messages?.[0];
      if (!last) return "";
      const message = (await (await api.get(`${MAILBOX}/api/v1/message/${last.ID}`)).json()) as { readonly Text: string };
      token = /token=([A-Za-z0-9_.-]+)/.exec(message.Text)?.[1] ?? "";
      return token === but ? "" : token;
    }, { timeout: 30_000 })
    .not.toBe("");
  return token;
}

/** The email of somebody made for a test, from their name. */
export function addressOf(name: string): string {
  return `${name.toLowerCase()}@example.org`;
}

/** A password nobody else has. */
export function newPassword(): string {
  return crypto.randomBytes(18).toString("base64url");
}

/** A browser of its own, signed in as nobody, that speaks English; it reaches the campus at another address when given one. */
export async function freshPage(browser: Browser, address = test.info().project.use.baseURL): Promise<Page> {
  const context = await browser.newContext({ storageState: { cookies: [], origins: [] }, baseURL: address, locale: "en-GB", extraHTTPHeaders: { "Accept-Language": "en-GB,en;q=0.9" } });
  context.setDefaultTimeout(SOON.timeout);
  return settling(await context.newPage());
}

/** Writes the name and the password in the form of the sign-in the page shows, and sends them. */
export async function giveCredentials(page: Page, email: string, password: string): Promise<void> {
  await page.getByRole("textbox", { name: t("signin.name") }).fill(email);
  await page.getByLabel(t("signin.password")).first().fill(password);
  await page.getByRole("button", { name: t("signin.submit") }).click();
}

/** Opens the sign-in, writes the name and the password and sends them. */
export async function enter(page: Page, email: string, password: string): Promise<void> {
  await page.goto("/sign-in");
  await giveCredentials(page, email, password);
}

/** Signs somebody in from the page of the sign-in. */
export async function signIn(page: Page, email: string, password: string): Promise<void> {
  await enter(page, email, password);
  await expect(page).toHaveURL(/\/$/, SOON);
}

/** Gives somebody a name and English as their language, as the campus does. */
async function introduce(admin: Page, id: string, name: string): Promise<void> {
  const profile = await admin.request.get(`/api/v1/users/accounts/${id}/profile`);
  await change(admin, "PUT", `/users/accounts/${id}/profile`, { display_name: name, language_code: "en" }, { "If-Match": profile.headers()["etag"] ?? '"0"' });
}

/** Somebody the campus creates with a password chosen for them, signed in; whoever asks takes them away. */
export async function created(admin: Page, browser: Browser, name: string): Promise<Somebody> {
  const email = addressOf(name);
  const password = newPassword();
  const { campus } = await self(admin);
  const { id } = await change<{ readonly id: string }>(admin, "POST", `/identity/campuses/${campus}/accounts`, { email, password });
  await introduce(admin, id, name);
  const page = await freshPage(browser);
  await signIn(page, email, password);
  return { id, name, email, password, page };
}

/** Somebody invited by the campus who chooses a password from the email and signs in; whoever asks takes them away. */
export async function invited(admin: Page, browser: Browser, name: string): Promise<Somebody> {
  const email = addressOf(name);
  const password = newPassword();
  const { campus } = await self(admin);
  const { id } = await change<{ readonly id: string }>(admin, "POST", `/identity/campuses/${campus}/accounts`, { email });
  const page = await freshPage(browser);
  await page.goto(`/invitation#token=${await tokenFor(admin.request, email)}`);
  await page.getByRole("textbox", { name: t("password.new"), exact: true }).fill(password);
  await page.getByRole("textbox", { name: t("password.confirm"), exact: true }).fill(password);
  await page.getByRole("button", { name: t("password.store") }).click();
  await expect(page.getByText(t("activate.done"))).toBeVisible(SOON);
  await introduce(admin, id, name);
  await signIn(page, email, password);
  return { id, name, email, password, page };
}

/** The accounts of the campus with an email. */
export async function accountsOf(admin: Page, email: string): Promise<readonly { readonly id: string; readonly status: string }[]> {
  const { campus } = await self(admin);
  const { items } = await read<{ readonly items: readonly { readonly id: string; readonly status: string; readonly email: string | null }[] }>(admin, `/identity/campuses/${campus}/accounts?q=${encodeURIComponent(email)}`);
  return items.filter((account) => account.email === email);
}

/** Takes away for good whoever has an email, as the campus does for them: a request for the deletion, which needs nobody's approval. */
export async function takeAway(admin: Page, email: string): Promise<void> {
  for (const { id } of await accountsOf(admin, email)) {
    await change(admin, "POST", "/privacy/requests", { account: id, kind: "deletion", reason: "Made for a test" });
  }
  await expect.poll(() => accountsOf(admin, email), { message: `${email} is taken away`, timeout: 30_000 }).toEqual([]);
}
