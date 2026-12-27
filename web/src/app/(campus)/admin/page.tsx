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

/** The pages of the tabs of the administration, each asked with `?tab=`. */

import type { Metadata } from "next";

import { optional } from "../../../api/server";
import type { ScopeSetting } from "../../../api/types";
import { AdminOverview } from "../../../features/admin/AdminOverview";
import { everyPlugin } from "../../../features/admin/plugins/read";
import { needsReview } from "../../../features/admin/plugins/words";
import { offeredReports } from "../../../features/reports/report-data";
import { abilitiesIn } from "../../../features/session/abilities";
import { signedInAccount } from "../../../features/session/current-account";
import { requestI18n } from "../../../i18n/server";

/** The props of the page. */
interface AdminProps {
  readonly searchParams: Promise<Record<string, string | string[] | undefined>>;
}

/** The title of the page, in the language of the request. */
export async function generateMetadata(): Promise<Metadata> {
  const { t } = await requestI18n();
  return { title: t("admin.title") };
}

/** The groups of a tab and their pages. */
export default async function AdminPage({ searchParams }: AdminProps) {
  const { tab } = await searchParams;
  const campus = (await signedInAccount()).campus;
  const [settings, can, { reports }] = await Promise.all([optional<ScopeSetting[]>(`/settings/scopes/${campus}`, []), abilitiesIn(campus), offeredReports(campus)]);
  // What failed is told on the first page, or nobody would know until somebody missed it.
  const any = async (permission: string, address: string) => can.has(permission) && (await optional<{ readonly items: readonly unknown[] }>(address, { items: [] })).items.length > 0;
  const [plugins, reactions, tasks] = await Promise.all([
    can.has("plugins.manage") ? everyPlugin().then((all) => all?.some(needsReview) ?? false) : false,
    any("events.delivery.manage", "/events/deliveries?limit=1"),
    any("tasks.job.manage", "/tasks/jobs?state=failed&limit=1"),
  ]);
  return <AdminOverview tab={typeof tab === "string" ? tab : null} settings={settings} can={[...can]} reports={reports} failed={{ reactions, tasks }} plugins={plugins} />;
}
