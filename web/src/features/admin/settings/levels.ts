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
 * The levels the settings of a module can be read and set at by the person: the campus, and the whole platform when
 * they may set it there; read on the server for the pages of settings.
 */

import { optional } from "../../../api/server";
import type { ScopeSetting } from "../../../api/types";
import { OUTLINES } from "../../../plugins/outlines.generated";
import { WIDGETS } from "../../../plugins/widgets.generated";
import type { Level } from "./ModuleSettings";

/** A scope of the path of the campus. */
interface Step {
  readonly id: string;
  readonly kind: string;
}

/** The settings of a module at the level asked, with the levels offered. */
export interface Leveled {
  readonly level: Level;
  readonly levels: readonly Level["kind"][];
  readonly settings: readonly ScopeSetting[];
  readonly installed: Readonly<Record<string, readonly string[]>>;
}

/** `await leveled(campus, "identity", "platform")`: null when the person may set none of them. */
export async function leveled(campus: string, module: string, asked: unknown): Promise<Leveled | null> {
  const path = await optional<Step[]>(`/access/scopes/${campus}/path`, []);
  const platform = path.find((s) => s.kind === "platform")?.id ?? null;
  const [atCampus, atPlatform] = await Promise.all([
    optional<ScopeSetting[]>(`/settings/scopes/${campus}`, []),
    platform ? optional<ScopeSetting[]>(`/settings/scopes/${platform}`, []) : Promise.resolve([] as ScopeSetting[]),
  ]);
  const own = (list: readonly ScopeSetting[]) => list.filter((s) => s.module === module);
  const levels: Level["kind"][] = [...(own(atCampus).length ? (["campus"] as const) : []), ...(own(atPlatform).length ? (["platform"] as const) : [])];
  if (!levels.length) return null;
  const kind: Level["kind"] = asked === "platform" && levels.includes("platform") ? "platform" : levels[0]!;
  return {
    level: { kind, scope: kind === "platform" ? platform! : campus },
    levels,
    settings: own(kind === "platform" ? atPlatform : atCampus),
    installed: { outline: Object.keys(OUTLINES), widget: Object.keys(WIDGETS) },
  };
}
