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

/** What is wrong with a package, told by item. */

import { describe, expect, it } from "vitest";

import { ApiError } from "../../src/api/problem";
import { packageProblems } from "../../src/features/admin/automation/package-problems";
import english from "../../src/i18n/strings/en.json";
import spanish from "../../src/i18n/strings/es.json";
import { translatorOf } from "../../src/i18n/translator";

/** The package of a file. */
const CONTENT = {
  format: 1,
  terms: [
    { code: "course", language: "en" },
    { code: "lecturer", language: "en" },
  ],
  fields: [{ kind: "users.account", code: "city", name: "City" }],
  layouts: [{ page_kind: "customise.dashboard" }],
  rules: [{ name: "Welcome" }],
};

/** The refusal of the API for some fields. */
const refusal = (...fields: [string, string][]) => new ApiError(422, "customise.package_invalid", {}, fields.map(([field, rule]) => ({ field, rule })));

const t = translatorOf("en", english);

describe("what is wrong with a package", () => {
  it("names each item as the file does, with its kind and why it is not taken", () => {
    const problems = packageProblems(t, refusal(["terms[1].code", "one_of"], ["fields[0].type", "unchangeable"], ["rules[0].name", "ambiguous"], ["layouts[0]", "locked_above"]), CONTENT);
    expect(problems.map((p) => [p.kind, p.item])).toEqual([
      ["terms", "lecturer"],
      ["fields", "City"],
      ["rules", "Welcome"],
      ["layouts", "customise.dashboard"],
    ]);
    expect(problems[0]?.why).toBe(english["admin.packages.rule.one_of"]);
    expect(problems[3]?.why).toBe(english["field.rule.locked_above"]);
  });

  it("tells once what an item breaks in several places", () => {
    const problems = packageProblems(t, refusal(["layouts[0].placements.0.w", "range"], ["layouts[0].placements.1.w", "range"]), CONTENT);
    expect(problems).toHaveLength(1);
  });

  it("tells what is wrong with a kind as a whole and with the package", () => {
    const problems = packageProblems(t, refusal(["terms", "length"], ["format", "one_of"], ["theme.primary", "unheard_of"]), CONTENT);
    expect(problems).toEqual([
      { kind: "terms", item: null, why: english["admin.packages.rule.length.list"] },
      { kind: null, item: null, why: english["admin.packages.rule.one_of.package"] },
      { kind: "theme", item: null, why: english["field.rule.other"] },
    ]);
  });

  it("counts the place of an item the file does not name, and says nothing of any other failure", () => {
    expect(packageProblems(t, refusal(["terms[4].code", "one_of"]), null)[0]?.item).toBe("5");
    expect(packageProblems(t, new Error("not JSON"), null)).toEqual([]);
  });

  it("has every reason in every language", () => {
    const reasons = (texts: object) => Object.keys(texts).filter((key) => key.startsWith("admin.packages.rule."));
    expect(reasons(spanish)).toEqual(reasons(english));
  });
});
