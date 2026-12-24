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

/**
 * What the pages write and draw of the plugins the campus installed: their names, those of their settings, permissions
 * and pages, and their icons. What a plugin says itself comes in its views, already in the language of the person.
 */

import { optional } from "../../api/server";
import type { AvailableWidget, PluginNames } from "../../api/types";
import INSTALLED from "../../plugins/installed.generated.json";

/** What there is of the plugins for who is not signed in. */
export const NO_NAMES: PluginNames = { texts: {}, icons: {} };

/** The names and the icons of the installed plugins, in a language. */
export const namesOf = (language: string): Promise<PluginNames> => optional<PluginNames>(`/plugins/names/${encodeURIComponent(language)}`, NO_NAMES);

/** The widgets of a page this client can show: those built with it and those of the plugins the campus installed. */
export function shownHere(widgets: readonly AvailableWidget[], names: PluginNames): AvailableWidget[] {
  return widgets.filter(({ code }) => INSTALLED.widget.includes(code) || Object.hasOwn(names.texts, `${code}.name`));
}
