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

/** The drawing of an icon a plugin brings, as the design system takes it. */

/** What a drawing may hold: shapes, and nothing that runs, loads or styles. */
const DRAWING = /^<svg(?: (?:xmlns|viewBox|width|height)="[^"<>]*")+>(?:<(?:path|circle|ellipse|rect|polygon|g)(?: [a-z][a-zA-Z-]*="[^"<>]*")*\/?>|<\/(?:path|circle|ellipse|rect|polygon|g)>)+<\/svg>$/;

/** What an attribute of a shape may not be: the component gives the colour, and nothing else is taken from outside. */
const FORBIDDEN = / (?:on[a-z]+|style|href|fill|class)="/i;

/**
 * `drawingOf("web/icons/compass.svg", text)`: the drawing without comments or room between its shapes.
 *
 * @throws When the file is not named as an icon, or holds more than shapes in the colour of the text.
 */
export function drawingOf(file: string, text: string): { readonly name: string; readonly svg: string } {
  const name = /(?:^|[\\/])([a-z0-9_]+)\.svg$/.exec(file)?.[1];
  if (!name) throw new Error(`${file}: an icon is <name>.svg, in lower-case letters, digits and _`);
  const svg = text
    .replace(/<\?xml[^>]*\?>|<!--[\s\S]*?-->/g, "")
    .replace(/\s+/g, " ")
    .replace(/> </g, "><")
    .replace(/ (?=\/?>)/g, "")
    .trim();
  if (!DRAWING.test(svg) || FORBIDDEN.test(svg)) throw new Error(`${file}: an icon is shapes in the colour of the text, without fill, styles, links or scripts`);
  return { name, svg };
}
