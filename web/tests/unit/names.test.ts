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

import { readFileSync } from "node:fs";
import path from "node:path";

import { describe, expect, it } from "vitest";

import { moduleIcon } from "../../src/features/admin/sections";
import { BUNDLES } from "../../src/i18n/generated/bundles";
import { componentAbout, componentName, optionName, settingHint, settingName } from "../../src/i18n/names";

/** What the modules of the build declare, for their settings. */
interface Reference {
  readonly modules: readonly {
    readonly name: string;
    readonly settings: readonly { readonly key: string; readonly accepts: { readonly options?: readonly string[] } }[];
    readonly widgets: readonly { readonly code: string; readonly settings: readonly { readonly key: string; readonly accepts: { readonly options?: readonly string[] } }[] }[];
  }[];
}

const reference = JSON.parse(readFileSync(path.resolve(import.meta.dirname, "../../../docs/03-design/reference.json"), "utf8")) as Reference;

/** The messages of some texts. */
const messages = (texts: Readonly<Record<string, string>>) => (key: string) => texts[key] ?? key;

describe("the names of what a module declares", () => {
  it("come from its own texts, and from its codes when it has none", () => {
    const t = messages({
      "local_attendance.name": "Attendance",
      "local_attendance.about": "The registers of every session.",
      "local_attendance.setting.from": "First hour",
      "local_attendance.setting.from.hint": "Registers open at this hour.",
      "local_attendance.choice.mode.strict": "Strict",
    });
    expect([componentName(t, "local_attendance"), componentName(t, "local_other")]).toEqual(["Attendance", "local_other"]);
    expect([componentAbout(t, "local_attendance"), componentAbout(t, "local_other")]).toEqual(["The registers of every session.", undefined]);
    expect([settingName(t, "local_attendance.from", "The first hour"), settingName(t, "local_attendance.to", "The last hour")]).toEqual(["First hour", "The last hour"]);
    expect([settingHint(t, "local_attendance.from"), settingHint(t, "local_attendance.to")]).toEqual(["Registers open at this hour.", undefined]);
    expect([optionName(t, "local_attendance.mode", "strict"), optionName(t, "local_attendance.mode", "loose")]).toEqual(["Strict", "loose"]);
  });

  it("are there in every language of the client for the modules of the build", () => {
    const missing = Object.entries(BUNDLES).flatMap(([language, { texts, missing: english }]) => {
      const has = (key: string) => key in texts && !english.includes(key);
      const named = reference.modules.flatMap((module) => [
        `${module.name}.name`,
        ...[...module.settings.map((s) => ({ ...s, owner: module.name, name: s.key.slice(module.name.length + 1) })), ...module.widgets.flatMap((w) => w.settings.map((s) => ({ ...s, owner: w.code, name: s.key })))].flatMap((s) => [
          `${s.owner}.setting.${s.name}`,
          ...(s.accepts.options ?? []).map((option) => `${s.owner}.choice.${s.name}.${option}`),
        ]),
      ]);
      return named.filter((key) => !has(key)).map((key) => `${language}: ${key}`);
    });
    expect(missing).toEqual([]);
  });
});

describe("the icon of the settings of a module", () => {
  it("is that of its plugin when it brings one, and the one of settings otherwise", async () => {
    const { defineIcons } = await import("@kampus/ui");
    defineIcons({ "local_attendance.icon": "<svg></svg>" });
    expect([moduleIcon("local_attendance"), moduleIcon("local_other"), moduleIcon("courses")]).toEqual(["local_attendance.icon", "tune", "school"]);
  });
});
