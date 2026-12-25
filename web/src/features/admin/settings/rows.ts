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

/** The rows of a setting that is a list, such as the options of a question, as the editor changes them. */

import type { StoredKind } from "../../../api/types";

/** A row: its identifier and a value for each of its fields. */
export type Row = Readonly<Record<string, unknown>> & { readonly id: string };

/** The kind of a setting that is a list of rows. */
export type RowsKind = Extract<StoredKind, { readonly type: "rows" }>;

/** An identifier for a row, which people's answers will point to. It is asked of the browser, on any address. */
export function identifier(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  bytes[6] = (bytes[6]! & 0x0f) | 0x40;
  bytes[8] = (bytes[8]! & 0x3f) | 0x80;
  const hex = [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("");
  return [hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join("-");
}

/** What a field has before anybody fills it in. */
function empty(kind: StoredKind): unknown {
  if (kind.type === "boolean") return false;
  if (kind.type === "integer" || kind.type === "decimal") return Math.max(0, kind.min);
  if (kind.type === "choice") return kind.options[0] ?? "";
  return kind.type === "rows" ? [] : "";
}

/** `rowsOf(value)`: the rows of a value, none when it is not a list. */
export function rowsOf(value: unknown): readonly Row[] {
  return Array.isArray(value) ? (value as readonly Row[]) : [];
}

/** `newRow(kind)`: a row with nothing filled in. */
export function newRow(kind: RowsKind): Row {
  return { ...Object.fromEntries(kind.fields.map((field) => [field.key, empty(field.kind)])), id: identifier() };
}
