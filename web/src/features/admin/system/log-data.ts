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

/** What the audit log reads on the server: what it keeps and its first page, as the address asks for it. */

import { optional } from "../../../api/server";
import type { AuditedType, AuditPage } from "../../../api/types";
import { requestI18n } from "../../../i18n/server";
import { TABLE_SIZE } from "../../lists/pages";
import { EVERYTHING, logAddress, type LogAsked, type LogPage, withNames } from "./log";

/** The parameters of the address of a page. */
export type Asked = Readonly<Record<string, string | string[] | undefined>>;

/** The start of the log of a scope. */
export interface LogData {
  readonly types: readonly AuditedType[];
  readonly address: string;
  readonly first: LogPage;
}

/** `askedOf(EVERY_TASK, params)`: what the address of a page asks of a list, and what is asked usually where it says nothing. */
export function askedOf<K extends string>(usual: Readonly<Record<K, string>>, asked: Asked): Record<K, string> {
  return Object.fromEntries((Object.keys(usual) as K[]).map((name) => [name, typeof asked[name] === "string" ? asked[name] : usual[name]])) as Record<K, string>;
}

/** `await logData(campus, course, params)`: the log of a scope, or nothing for whoever may not read it. */
export async function logData(campus: string, scope: string, params: Asked): Promise<LogData | null> {
  const { timeZone } = await requestI18n();
  const asked: LogAsked = askedOf(EVERYTHING, params);
  const address = logAddress(scope, asked, timeZone ?? "UTC")(TABLE_SIZE);
  const [types, page] = await Promise.all([optional<AuditedType[]>(`/events/scopes/${scope}/audited-types`, []), optional<AuditPage | null>(address, null)]);
  return page ? { types, address, first: await withNames(campus, scope, page, optional) } : null;
}
