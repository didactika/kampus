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
 * The test of the end-to-end tests, with what each one needs to leave the campus as it found it: `undo`, what takes
 * away what the test made, and `person`, somebody of its own for whatever changes a home, a profile or a preference.
 */

import { test as base } from "@playwright/test";

import { addressOf, created, type Somebody, takeAway } from "./people";
import { settling, stamp } from "./support";

/** What the tests are given besides a page. */
interface Given {
  /** Tells how something the test makes is taken away; the last told is the first done. */
  readonly undo: (what: () => Promise<unknown>) => void;
  /** Somebody created for the test, signed in in a browser of their own and taken away after it. */
  readonly person: (name: string) => Promise<Somebody>;
}

/**
 * `test("…", async ({ page, undo, person }) => { … })`. What is told to `undo` runs when the test ends, however it
 * ends: it has a time of its own, so a test that runs out of its time leaves nothing behind either, and whatever could
 * not be taken away fails the test.
 */
export const test = base.extend<Given>({
  page: async ({ page }, use) => use(settling(page)),
  undo: [
    async ({ page }, use) => {
      const told: (() => Promise<unknown>)[] = [];
      await use((what) => void told.push(what));
      page.setDefaultTimeout(15_000);
      const failed: string[] = [];
      for (const what of told.reverse()) await what().catch((error: unknown) => failed.push(error instanceof Error ? error.message : String(error)));
      if (failed.length) throw new Error(`something the test made was left behind:\n${failed.join("\n")}`);
    },
    { timeout: 90_000 },
  ],
  person: async ({ page, browser, undo }, use) => {
    await use(async (name) => {
      const called = `${name}-${stamp()}`;
      undo(() => takeAway(page, addressOf(called)));
      return created(page, browser, called);
    });
  },
});
