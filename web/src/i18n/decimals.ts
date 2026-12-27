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

/** Numbers with decimals as people write them: with the decimal mark of their language, a comma or a point. */

/** The decimal marks of the languages. */
const MARK = /[,٫]/;

/** `decimalOf(" 7,5 ")`: "7.5", a number somebody wrote as the API takes it, with either mark and while it is not finished; any other text as it is. */
export function decimalOf(text: string): string {
  return text
    .trim()
    .replace(MARK, ".")
    .replace(/^(-?)(?=\.\d)/, (_, sign: string) => `${sign}0`)
    .replace(/(?<=\d)\.$/, "");
}

/** Whether what somebody wrote is a number as it is kept: "7,50" is 7.5. */
export function isDecimal(text: string, kept: string | number | null | undefined): boolean {
  const said = decimalOf(text);
  const other = String(kept ?? "");
  return said === other || (said !== "" && other !== "" && Number(said) === Number(other));
}

/** The number somebody wrote; nothing when it is none. */
export function numberIn(text: string): number | null {
  const said = decimalOf(text);
  return said === "" || !Number.isFinite(Number(said)) ? null : Number(said);
}
