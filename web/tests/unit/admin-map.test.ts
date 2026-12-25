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

/** The map of the administration, by what whoever reads it may open. */

import { readFileSync } from "node:fs";
import path from "node:path";

import { describe, expect, it } from "vitest";

import { adminMap, pageName, pageOf, pagesOf, settingHref, tabOf } from "../../src/features/admin/sections";
import { translator } from "../../src/i18n/bundles";
import { TEXTS } from "../../src/i18n/generated/en";

/** The addresses of the pages of a map. */
const pages = (can: readonly string[], modules: readonly string[] = []) => pagesOf(adminMap(modules, can)).map((page) => page.href);

/** Every permission the platform declares, for the map of whoever may open everything. */
const EVERYTHING = (JSON.parse(readFileSync(path.resolve(import.meta.dirname, "../../../docs/03-design/reference.json"), "utf8")) as { readonly modules: readonly { readonly permissions?: readonly { readonly code: string }[] }[] }).modules.flatMap((module) => (module.permissions ?? []).map(({ code }) => code));

describe("the map of the administration", () => {
  it("shows only the pages the person may open, and no tab or group without any", () => {
    expect(pages(["customise.rule.manage", "courses.course.view"])).toEqual(["/admin/automation/rules"]);
    expect(adminMap([], ["customise.rule.manage"]).map((tab) => [tab.id, tab.groups.map((group) => group.id)])).toEqual([["general", ["automation"]]]);
    expect(pages([])).toEqual([]);
  });

  it("opens a page with any of its permissions", () => {
    expect(pages(["privacy.request.approve"])).toEqual(["/admin/privacy/requests"]);
  });

  it("has a page for the settings of each module given, in the tab of what they are about, and those of a plugin in the tab of the plugins", () => {
    expect(pages([], ["courses", "plugin_x"])).toEqual(["/admin/settings/courses", "/admin/settings/plugin_x"]);
    const tabs = (module: string) => adminMap([module], []).map((tab) => `${tab.id}/${tab.groups[0]?.id}`);
    expect(["identity", "records", "customise", "files", "plugin_x"].flatMap(tabs)).toEqual(["people/entry", "grades/grades", "appearance/look", "system/platform", "plugins/plugins"]);
  });

  it("leads once to the settings another page shows, and to their own page for whoever may not open that one", () => {
    const display = { module: "records", group: "grades", key: "records.display" };
    const both = adminMap(["records"], ["records.manage"]);
    expect(pagesOf(both).map((page) => page.href)).toEqual(["/admin/courses/grading"]);
    expect(settingHref(both, display)).toBe("/admin/courses/grading#records.display");
    const settings = adminMap(["records"], []);
    expect(pagesOf(settings).map((page) => page.href)).toEqual(["/admin/settings/records"]);
    expect(settingHref(settings, display)).toBe("/admin/settings/records#records.display");
  });

  it("has its tabs always in the same order, and no page in two of them", () => {
    const whole = adminMap(["courses", "plugin_x"], EVERYTHING);
    expect(whole.map((tab) => tab.id)).toEqual(["general", "people", "courses", "grades", "plugins", "appearance", "system", "reports"]);
    const all = pagesOf(whole).map((page) => page.href);
    expect(new Set(all).size).toBe(all.length);
  });

  it("has a page for each report the person may read, in the tab of the reports, and no group of them without any", () => {
    const map = adminMap([], ["events.audit.view"], [{ code: "users.absent", text: "users.report.absent", icon: "person" }]);
    expect(map.map((tab) => [tab.id, tab.groups.map((group) => group.id)])).toEqual([["reports", ["reports", "activity"]]]);
    expect(pageOf(map, "/admin/reports/users.absent")?.page).toMatchObject({ label: "users.report.absent", about: "users.report.absent.about" });
    expect(adminMap([], ["events.audit.view"])[0]?.groups.map((group) => group.id)).toEqual(["activity"]);
  });

  it("names every tab, group and page, and says a line about each group and page", () => {
    const whole = adminMap([], EVERYTHING);
    const keys = whole.flatMap((tab) => [tab.label, ...tab.groups.flatMap((group) => [group.label, `${group.label}.lead`, ...group.pages.flatMap((page) => [page.label, `${page.label}.short`])])]);
    expect(keys.filter((key) => !(key in TEXTS))).toEqual([]);
  });

  it("says that a page of settings is of settings, in every language and also for a plugin", () => {
    const modules = Object.keys(TEXTS).flatMap((key) => /^admin\.settings\.(?!of$)(\w+)$/.exec(key)?.[1] ?? []);
    expect(modules).toContain("notify");
    for (const [language, said] of [["en", /settings$/], ["es", /^Ajustes /]] as const) {
      const t = translator(language);
      const names = pagesOf(adminMap([...modules, "plugin_x"], [])).map((page) => pageName(t, page));
      expect(names).toHaveLength(modules.length + 1);
      expect(names.filter((name) => !said.test(name))).toEqual([]);
    }
  });

  it("knows the page an address belongs to", () => {
    const map = adminMap([], ["access.review"]);
    expect(pageOf(map, "/admin/roles/check")?.page.label).toBe("admin.page.check");
    expect(pageOf(map, "/admin/roles/r1")).toMatchObject({ tab: { id: "people" }, group: { id: "access" }, page: { href: "/admin/roles" } });
    expect(pageOf(map, "/admin")).toBeNull();
  });

  it("opens the first tab the person has when none, or one that is not theirs, is asked for", () => {
    const map = adminMap([], ["access.review", "tasks.job.manage"]);
    expect([tabOf(map, "system"), tabOf(map, null), tabOf(map, "plugins")].map((tab) => tab?.id)).toEqual(["system", "people", "people"]);
    expect(tabOf([], "system")).toBeUndefined();
  });
});
