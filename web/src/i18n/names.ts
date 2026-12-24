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
 * The words of what the server declares, from the texts of the module or the plugin that declares it: its own name
 * (`<module>.name`, `<module>.about`), those of its settings, whether of a scope or of a widget
 * (`<module>.setting.<key>`, with `.hint`), and those of the options of a choice (`<module>.choice.<key>.<option>`).
 */

import { textOr, type Translate } from "./translator";

/** The parts of a declared key: `courses.group_mode` is `group_mode` of `courses`. */
function parts(key: string): readonly [owner: string, name: string] {
  const dot = key.indexOf(".");
  return [key.slice(0, dot), key.slice(dot + 1)];
}

/** The text of a key, or none when no language has it. */
function text(t: Translate, key: string): string | undefined {
  return textOr(t, key, "") || undefined;
}

/** `componentName(t, "outline_sections")`: the name of a module or a plugin, or its code. */
export function componentName(t: Translate, code: string): string {
  return text(t, `${code}.name`) ?? code;
}

/** `settingsName(t, "notify")`: the name of the page of the settings of a module or a plugin, told apart from the page of the thing itself. */
export function settingsName(t: Translate, code: string): string {
  return text(t, `admin.settings.${code}`) ?? t("admin.settings.of", { name: componentName(t, code) });
}

/** `componentAbout(t, "courses")`: what a module or a plugin says of itself, when it does. */
export function componentAbout(t: Translate, code: string): string | undefined {
  return text(t, `${code}.about`);
}

/** `settingName(t, "courses.group_mode", summary)`: the name of a setting, or what is said otherwise. */
export function settingName(t: Translate, key: string, otherwise: string): string {
  const [owner, name] = parts(key);
  return text(t, `${owner}.setting.${name}`) ?? otherwise;
}

/** `settingHint(t, "courses.group_mode")`: what helps fill a setting in, when its module says. */
export function settingHint(t: Translate, key: string): string | undefined {
  const [owner, name] = parts(key);
  return text(t, `${owner}.setting.${name}.hint`);
}

/** `optionName(t, "notify.messaging", "campus")`: the name of an option of a setting, or the option itself. */
export function optionName(t: Translate, key: string, option: string): string {
  const [owner, name] = parts(key);
  return text(t, `${owner}.choice.${name}.${option}`) ?? option;
}
