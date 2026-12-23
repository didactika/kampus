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

/**
 * How a widget names its settings: in the strings of its plugin, under `<plugin>.setting.<key>`, and the options of a
 * choice under `<plugin>.choice.<key>.<option>`; a text its plugin lacks shows its key.
 */

/** Gives the text of a key, or the key itself when there is none. */
type Translate = (key: string) => string;

/** The text of a key, or something else when there is none. */
const textOr = (t: Translate, key: string, otherwise: string) => (t(key) === key ? otherwise : t(key));

/** The name of a setting of a widget. */
export const settingName = (t: Translate, widget: string, setting: string) => textOr(t, `${widget}.setting.${setting}`, setting);

/** The name of an option of a setting of a widget. */
export const optionName = (t: Translate, widget: string, setting: string, option: string) => textOr(t, `${widget}.choice.${setting}.${option}`, option);
