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


/** The types of activity and material as the editor of a course reads them, and their names. */

import type { StoredKind } from "../../../api/types";
import type { Translate } from "../../../i18n/translator";

/** A type of activity or material. */
export interface ModuleType {
  readonly code: string;
  readonly kind: "activity" | "material" | string;
  readonly summary: string;
  readonly features: readonly string[];
  readonly enabled: boolean;
  readonly settings: readonly { readonly key: string; readonly kind: StoredKind }[];
}

/** An item of the recycle bin of a course. */
export interface BinItem {
  readonly module: string;
  readonly title: string;
  readonly type: string;
  readonly deleted_at: string;
  readonly expires_at: string;
}

/** The icon of a type. */
export function typeIcon(type: ModuleType | undefined): string {
  if (!type) return "extension";
  if (type.features.includes("files")) return "attach_file";
  return type.kind === "material" ? "article" : "assignment";
}

/** `typeName(t, type)`: the name of a type in the language of the reader, or what it is. */
export function typeName(t: Translate, type: Pick<ModuleType, "code" | "summary">): string {
  const key = `${type.code}.type`;
  const text = t(key);
  return text === key ? type.summary : text;
}
