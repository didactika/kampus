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

/** The exceptions of an activity as a form writes them and as a list tells them. */

import type { Schema } from "@kampus/sdk";

import { momentInput, momentOf } from "../../../i18n/moments";
import { LIMITS, type Limit } from "./places";

/** An exception as the API gives it. */
export type Exception = Schema<"Exception">;

/** Whom an exception is for: a person or a group. */
export interface Whom {
  readonly kind: "person" | "group";
  readonly id: string;
}

/** `whomOf(exception.target)`. */
export function whomOf(target: Exception["target"]): Whom {
  return "group" in target ? { kind: "group", id: target.group } : { kind: "person", id: target.person };
}

/** What the fields of an exception hold; an empty one changes nothing. */
export type Written = Readonly<Record<Limit, string>>;

/** The fields with nothing written. */
export const BLANK = Object.fromEntries(LIMITS.map((key) => [key, ""])) as Written;

/** `writtenOf(exception, zone)`: an exception as its fields show it, the time in minutes. */
export function writtenOf(exception: Exception, zone: string): Written {
  const text = (key: Limit) => {
    const value = exception[key];
    if (value === null || value === undefined) return "";
    if (key === "time_limit_seconds") return String(Math.ceil(Number(value) / 60));
    return key === "attempts" ? String(value) : momentInput(String(value), zone);
  };
  return Object.fromEntries(LIMITS.map((key) => [key, text(key)])) as Written;
}

/** `valuesOf(written, zone)`: what is sent; what was left empty is null. */
export function valuesOf(written: Written, zone: string): Readonly<Record<Limit, string | number | null>> {
  const value = (key: Limit) => {
    const text = written[key].trim();
    if (!text) return null;
    if (key === "time_limit_seconds") return Number(text) * 60;
    return key === "attempts" ? Number(text) : momentOf(text, zone);
  };
  return Object.fromEntries(LIMITS.map((key) => [key, value(key)])) as Readonly<Record<Limit, string | number | null>>;
}
