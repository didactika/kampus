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

/** Every text the code of the client asks for exists, and every text that exists is asked for. */

import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";

import { describe, expect, it } from "vitest";

import english from "../../src/i18n/strings/en.json";
import { TEXTS } from "../../src/i18n/generated/en";

const web = path.resolve(import.meta.dirname, "../..");
const plugins = path.resolve(web, "../crates/widget/plugins");

/** The source files of a folder. */
function sources(folder: string): string[] {
  return readdirSync(folder, { recursive: true, encoding: "utf8" })
    .filter((file) => /\.tsx?$/.test(file) && !/generated|node_modules/.test(file))
    .map((file) => readFileSync(path.join(folder, file), "utf8"));
}

const code = [...sources(path.join(web, "src")), ...sources(plugins)];

/** The keys of a text or of its plural forms. */
const known = (key: string) => key in TEXTS || `${key}.other` in TEXTS;

describe("the texts of the client", () => {
  it("exist when the code asks for them", () => {
    const asked = code.flatMap((text) => [...text.matchAll(/\bt\(\s*"([a-z][\w.-]*)"/g)].map((found) => found[1]!));
    expect(asked.length).toBeGreaterThan(500);
    expect([...new Set(asked)].filter((key) => !known(key))).toEqual([]);
  });

  it("are asked for, by their whole key or by a key made of parts", () => {
    const whole = new Set(code.flatMap((text) => [...text.matchAll(/["'`]([a-z][\w-]*(?:\.[\w-]+)*)["'`]/g)].map((found) => found[1]!)));
    const made = [...new Set(code.flatMap((text) => [...text.matchAll(/`([a-z][\w.-]*(?:\$\{[^}]*\}[\w.-]*)+)`/g)].map((found) => found[1]!)))].map(
      (key) => new RegExp(`^${key.replace(/\$\{[^}]*\}/g, "*").replace(/\./g, "\\.").replace(/\*/g, ".+")}$`),
    );
    // The names of a category or a page of the administration come from its tree, which says the whole key of its name.
    const asked = (key: string) => whole.has(key) || made.some((form) => form.test(key)) || whole.has(key.replace(/\.(lead|short)$/, ""));
    const plural = /\.(zero|one|two|few|many|other)$/;
    expect(Object.keys(english).filter((key) => !asked(key) && !(plural.test(key) && asked(key.replace(plural, ""))))).toEqual([]);
  });
});
