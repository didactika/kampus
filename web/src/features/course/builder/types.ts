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
import { textOr, type Translate } from "../../../i18n/translator";

/** A type of activity or material. */
export interface ModuleType {
  readonly code: string;
  readonly kind: "activity" | "material" | string;
  readonly summary: string;
  readonly icon?: string | null;
  readonly features: readonly string[];
  readonly enabled: boolean;
  readonly settings: readonly { readonly key: string; readonly kind: StoredKind; /** Whether few people change it. */ readonly more?: boolean }[];
}

/** An item of the recycle bin of a course. */
export interface BinItem {
  readonly module: string;
  readonly title: string;
  readonly type: string;
  readonly deleted_at: string;
  readonly expires_at: string;
}

/** The icon of a type, as its module declares it; the one of any plugin without it. */
export function typeIcon(type: Pick<ModuleType, "icon"> | undefined): string {
  return type?.icon ?? "extension";
}

/** `typeName(t, type)`: the name of a type, `<type>.type`, or that of the plugin that is the type; otherwise what it is. One the site no longer has says so. */
export function typeName(t: Translate, type: Pick<ModuleType, "code" | "summary"> | undefined): string {
  if (!type) return t("activity.type.gone");
  return textOr(t, `${type.code}.type`, textOr(t, `${type.code}.name`, type.summary));
}
