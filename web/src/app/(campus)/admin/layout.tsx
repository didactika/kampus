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

/** The administration: its tabs above the page open, with the settings of the campus for its search. */

import { notFound } from "next/navigation";
import type { ReactNode } from "react";

import { optional } from "../../../api/server";
import type { ScopeSetting } from "../../../api/types";
import { AdminFrame } from "../../../features/admin/AdminFrame";
import { adminMap } from "../../../features/admin/sections";
import { offeredReports } from "../../../features/reports/report-data";
import { abilitiesIn } from "../../../features/session/abilities";
import { signedInAccount } from "../../../features/session/current-account";

/** The frame of every page of the administration, which is not found for whoever administers nothing. */
export default async function AdminLayout({ children }: { readonly children: ReactNode }) {
  const campus = (await signedInAccount()).campus;
  const [settings, can, { reports }] = await Promise.all([optional<ScopeSetting[]>(`/settings/scopes/${campus}`, []), abilitiesIn(campus), offeredReports(campus)]);
  if (!settings.length && !adminMap([], [...can], reports).length) notFound();
  return (
    <AdminFrame settings={settings} can={[...can]} reports={reports}>
      {children}
    </AdminFrame>
  );
}
