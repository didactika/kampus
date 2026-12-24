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

/** A file on its way: the connection is cut in the middle, the rest is sent when it is back, and whoever it is for gets it whole. */

import { expect } from "@playwright/test";
import crypto from "node:crypto";

import { test } from "./fixtures";
import { freshPage, signIn } from "./people";
import { enrol, firstCourse, reachable, SOON, stamp, t, wayInto } from "./support";
import { tunnelTo } from "./tunnel";

test("a file of a message goes on from where a cut left it, and its reader opens it whole", async ({ page, undo, person, browser }) => {
  test.setTimeout(150_000);
  const [ana, luis] = [await person("Ana"), await person("Luis")];
  await enrol(page, await wayInto(page, undo, await firstCourse(page), { name: `E2E way ${stamp()}` }), [ana.id, luis.id]);
  const tunnel = await tunnelTo(test.info().project.use.baseURL!);
  undo(tunnel.close);
  const away = await freshPage(browser, tunnel.address);
  undo(() => away.context().close());
  await signIn(away, ana.email, ana.password);

  await away.goto("/messages");
  await away.getByRole("button", { name: t("messages.new"), exact: true }).click();
  const dialog = away.getByRole("dialog", { name: t("messages.new") });
  await dialog.getByRole("textbox", { name: t("messages.new.find") }).fill(luis.name);
  await dialog.getByRole("list", { name: t("messages.new.people") }).getByRole("button", { name: luis.name }).click();
  await dialog.getByRole("button", { name: t("messages.new.open") }).click();
  await expect(dialog).toBeHidden(SOON);

  // A text no part of which repeats, so a piece lost or sent twice would show.
  const content = Buffer.from(crypto.randomBytes(4_500_000).toString("hex"));
  const sent: { readonly from: string | undefined }[] = [];
  away.on("request", (request) => {
    if (request.method() === "PUT" && /\/files\/uploads\//.test(request.url())) sent.push({ from: request.headers()["content-range"] });
  });
  const back = tunnel.cutAfter(6_500_000, 1_500);
  await away.locator('input[type="file"]').setInputFiles({ name: "notes.txt", mimeType: "text/plain", buffer: content });
  await back;
  await expect(away.getByText(/^notes\.txt · /)).toBeVisible({ timeout: 45_000 });

  expect(sent.length, "the upload was cut").toBeGreaterThan(1);
  expect(sent[0]!.from, "the first time it is sent from its beginning").toBeUndefined();
  const last = /^bytes (\d+)-(\d+)\/(\d+)$/.exec(sent[sent.length - 1]!.from ?? "")!;
  expect(Number(last[1]), "what had arrived is not sent again").toBeGreaterThan(0);
  expect(Number(last[3])).toBe(content.length);

  await away.getByPlaceholder(t("messages.write")).fill("The notes of today.");
  await away.getByRole("button", { name: t("messages.send") }).click();
  await expect(away.getByText("The notes of today.").last()).toBeVisible(SOON);

  await luis.page.goto("/messages");
  await luis.page.getByRole("list", { name: t("messages.conversations") }).getByText(ana.name).click();
  const linked = luis.page.waitForResponse(/\/files\/files\/[0-9a-f-]+\/url$/);
  const opened = luis.page.context().waitForEvent("page");
  await luis.page.getByRole("button", { name: "notes.txt" }).click();
  const { url } = (await (await linked).json()) as { readonly url: string };
  await opened;
  const answer = await luis.page.request.get(reachable(luis.page, url));
  expect(answer.headers()["content-disposition"]).toContain("notes.txt");
  expect((await answer.body()).equals(content), "the file arrives whole").toBe(true);
});
