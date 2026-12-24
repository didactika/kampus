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
// @package   web/src
// @copyright 2026 Didactika
// @author    Hector Arrechea <hectorlazaroarrechea@gmail.com>
// @license   https://www.gnu.org/licenses/agpl-3.0.html AGPL-3.0-or-later
// @since     0.1.0
//
// SPDX-License-Identifier: AGPL-3.0-or-later
// ------------------------------------------------------------------------------

/** How the settings of a type are shown to whoever fills them in: what it is about first, then its dates, then its grade, and closed those few people change. */

import type { ModuleType } from "./types";

/** The settings of a type that are its dates and its limits, by the name every type gives them. */
const DATES: readonly string[] = ["opens_at", "due_at", "cutoff_at", "closes_at", "time_limit_seconds", "attempts"];

/** What the setting of a grade starts with. */
const GRADES = ["max_grade", "pass_grade", "grade_"];

/** A group of settings, by the key of its title. */
export interface SettingGroup {
  readonly code: "about" | "dates" | "grade";
  readonly settings: ModuleType["settings"];
}

/** `groupsOf(type.settings)`: the settings everybody fills in, in their groups, without the empty ones. */
export function groupsOf(settings: ModuleType["settings"]): readonly SettingGroup[] {
  const of = (key: string): SettingGroup["code"] => (DATES.includes(key) ? "dates" : GRADES.some((start) => key.startsWith(start)) ? "grade" : "about");
  return (["about", "dates", "grade"] as const).map((code) => ({ code, settings: settings.filter((setting) => !setting.more && of(setting.key) === code) })).filter((group) => group.settings.length > 0);
}

/** `othersOf(type.settings)`: the settings few people change. */
export const othersOf = (settings: ModuleType["settings"]): ModuleType["settings"] => settings.filter((setting) => setting.more);

/** What a course module may require of a person, in order. */
const RULES = ["manual", "view", "submit", "grade", "pass"] as const;

/** The feature of a type that a rule needs. */
const NEEDS: Readonly<Partial<Record<(typeof RULES)[number], string>>> = { submit: "submissions", grade: "grading", pass: "grading" };

/** `rulesOf(type)`: the rules that mean something for a type, by what it supports; all of them for one nobody knows. */
export function rulesOf(type: Pick<ModuleType, "features"> | undefined): readonly (typeof RULES)[number][] {
  // What is shown in the content of the course has no page to be seen.
  const seen = !type?.features.includes("inline");
  return RULES.filter((rule) => !type || (rule === "view" ? seen : !NEEDS[rule] || type.features.includes(NEEDS[rule])));
}
