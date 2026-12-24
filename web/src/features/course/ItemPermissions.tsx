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

/** The permissions a section or an activity of a course changes for a role, there and below, for whoever may change them. */

import { notFound } from "next/navigation";

import { overridesData } from "../admin/roles/overrides-data";
import { ScopeOverrides } from "../admin/roles/ScopeOverrides";
import { abilitiesIn } from "../session/abilities";

/** `<ItemPermissions scope={section.scope} kind="section" />`; whoever may not change them finds no page. */
export async function ItemPermissions({ scope, kind }: { readonly scope: string; readonly kind: "section" | "activity" }) {
  const [can, data] = await Promise.all([abilitiesIn(scope), overridesData(scope, kind)]);
  if (!can.has("access.review") || !can.has("access.override.update")) notFound();
  return <ScopeOverrides scope={scope} {...data} />;
}
