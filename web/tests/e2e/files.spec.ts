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
import fs from "node:fs";

import { test } from "./fixtures";
import { enrol, firstCourse, SOON, stamp, t, wayInto } from "./support";

test("a file of a message goes on from where a cut left it, and its reader downloads it whole", async ({ page, undo, person }) => {
  test.setTimeout(150_000);
  const [ana, luis] = [await person("Ana"), await person("Luis")];
  await enrol(page, await wayInto(page, undo, await firstCourse(page), { name: `E2E way ${stamp()}` }), [ana.id, luis.id]);

  await ana.page.goto("/messages");
  await ana.page.getByRole("button", { name: t("messages.new"), exact: true }).click();
  const dialog = ana.page.getByRole("dialog", { name: t("messages.new") });
  await dialog.getByRole("textbox", { name: t("messages.new.find") }).fill(luis.name);
  await dialog.getByRole("list", { name: t("messages.new.people") }).getByRole("button", { name: luis.name }).click();
  await dialog.getByRole("button", { name: t("messages.new.open") }).click();
  await expect(dialog).toBeHidden(SOON);

  // A text no part of which repeats, so a piece lost or sent twice would show.
  const content = Buffer.from(crypto.randomBytes(4_500_000).toString("hex"));
  const sent: { readonly from: string | undefined }[] = [];
  ana.page.on("request", (request) => {
    if (request.method() === "PUT" && /\/files\/uploads\//.test(request.url())) sent.push({ from: request.headers()["content-range"] });
  });
  const network = await ana.page.context().newCDPSession(ana.page);
  await network.send("Network.enable");
  const connection = (state: { readonly offline: boolean; readonly up: number }) => network.send("Network.emulateNetworkConditions", { offline: state.offline, latency: 0, downloadThroughput: -1, uploadThroughput: state.up });
  // Slow enough to be cut half-way.
  await connection({ offline: false, up: 1_500_000 });
  await ana.page.locator('input[type="file"]').setInputFiles({ name: "notes.txt", mimeType: "text/plain", buffer: content });
  const progress = ana.page.getByRole("progressbar", { name: t("messages.file.sending") });
  await expect.poll(async () => Number((await progress.getAttribute("aria-valuenow")) ?? 0), { timeout: 30_000, intervals: [100] }).toBeGreaterThan(60);
  await connection({ offline: true, up: 0 });
  await expect(progress, "the file waits for the connection").toBeVisible();
  await ana.page.waitForTimeout(1_500);
  await connection({ offline: false, up: -1 });
  await expect(ana.page.getByText(/^notes\.txt · /)).toBeVisible({ timeout: 45_000 });
  await connection({ offline: false, up: -1 });

  expect(sent.length, "the upload was cut").toBeGreaterThan(1);
  expect(sent[0]!.from, "the first time it is sent from its beginning").toBeUndefined();
  const last = /^bytes (\d+)-(\d+)\/(\d+)$/.exec(sent[sent.length - 1]!.from ?? "")!;
  expect(Number(last[1]), "what had arrived is not sent again").toBeGreaterThan(0);
  expect(Number(last[3])).toBe(content.length);

  await ana.page.getByPlaceholder(t("messages.write")).fill("The notes of today.");
  await ana.page.getByRole("button", { name: t("messages.send") }).click();
  await expect(ana.page.getByText("The notes of today.").last()).toBeVisible(SOON);

  await luis.page.goto("/messages");
  await luis.page.getByRole("list", { name: t("messages.conversations") }).getByText(ana.name).click();
  const taken = luis.page.context().waitForEvent("page").then((opened) => opened.waitForEvent("download"));
  await luis.page.getByRole("button", { name: "notes.txt" }).click();
  const file = await taken;
  expect(file.suggestedFilename()).toBe("notes.txt");
  expect(fs.readFileSync(await file.path()).equals(content), "the file arrives whole").toBe(true);
});
